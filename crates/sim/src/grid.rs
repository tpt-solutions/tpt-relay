// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Substation / feeder grid topology model with self-healing logic.
//!
//! Models the grid as an undirected multigraph of nodes (buses, sources,
//! loads) connected by edges (lines/breakers). Faults isolate a node; the
//! self-healing routine finds an alternate energized path to the isolated load
//! by opening/closing breakers in the topology, without human intervention.
//!
//! This is a *simulated topology first* model — see the Phase 2 ADR. No real
//! switching is performed; the routine returns a reconfiguration plan.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Identifier for a topology node.
pub type NodeId = u32;

/// Identifier for a topology edge (line/breaker).
pub type EdgeId = u32;

/// Classification of a grid node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeType {
    Source,
    Bus,
    Load,
}

/// A single line/breaker connecting two nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edge {
    pub id: EdgeId,
    pub from: NodeId,
    pub to: NodeId,
    /// If `Some`, this edge is a controllable breaker with the given state.
    pub breaker: Option<bool>,
}

/// A grid topology.
#[derive(Debug, Clone, Default)]
pub struct Grid {
    nodes: BTreeSet<NodeId>,
    node_types: BTreeMap<NodeId, NodeType>,
    edges: Vec<Edge>,
    /// Node ids currently faulted (de-energized / isolated).
    faults: BTreeSet<NodeId>,
}

impl Grid {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_node(&mut self, id: NodeId, ty: NodeType) {
        self.nodes.insert(id);
        self.node_types.insert(id, ty);
    }

    pub fn add_edge(&mut self, e: Edge) {
        self.edges.push(e);
        self.nodes.insert(e.from);
        self.nodes.insert(e.to);
    }

    pub fn fault(&mut self, id: NodeId) {
        self.faults.insert(id);
    }

    pub fn clear_fault(&mut self, id: NodeId) {
        self.faults.remove(&id);
    }

    pub fn is_faulted(&self, id: NodeId) -> bool {
        self.faults.contains(&id)
    }

    /// Neighbors of `n` over edges that are energized (breaker closed or not a
    /// breaker). Faulted nodes are not traversable.
    fn energized_neighbors(&self, n: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        for e in &self.edges {
            let closed = e.breaker.unwrap_or(true);
            if !closed {
                continue;
            }
            if e.from == n && !self.is_faulted(e.to) {
                out.push(e.to);
            } else if e.to == n && !self.is_faulted(e.from) {
                out.push(e.from);
            }
        }
        out
    }

    /// Returns the set of nodes energized from any `Source` node via BFS.
    pub fn energized_nodes(&self) -> BTreeSet<NodeId> {
        let sources: Vec<NodeId> = self
            .nodes
            .iter()
            .copied()
            .filter(|n| self.node_types.get(n) == Some(&NodeType::Source))
            .collect();
        let mut seen = BTreeSet::new();
        let mut q = VecDeque::new();
        for s in sources {
            if !self.is_faulted(s) {
                seen.insert(s);
                q.push_back(s);
            }
        }
        while let Some(n) = q.pop_front() {
            for nb in self.energized_neighbors(n) {
                if seen.insert(nb) {
                    q.push_back(nb);
                }
            }
        }
        seen
    }

    /// Self-healing: find breakers to toggle so that `target` (a load) becomes
    /// energized via an alternate path, if one exists. Returns the list of
    /// edge ids to close and edge ids to open, in order.
    ///
    /// Strategy: temporarily close every open breaker, run BFS from sources,
    /// and if `target` is reachable, compute the path and return the breakers
    /// on that path that need to be *closed* (others stay as-is). This is a
    /// simple, deterministic re-route — not an optimal islanding solver.
    pub fn self_heal(&self, target: NodeId) -> ReroutePlan {
        let energized = self.energized_nodes();
        if energized.contains(&target) {
            return ReroutePlan::none();
        }
        // Build a trial graph with all breakers forced closed.
        let mut trial = self.clone();
        for e in trial.edges.iter_mut() {
            if e.breaker.is_some() {
                e.breaker = Some(true);
            }
        }
        // BFS recording parent edges.
        let mut parent: BTreeMap<NodeId, EdgeId> = BTreeMap::new();
        let mut seen = BTreeSet::new();
        let mut q = VecDeque::new();
        for s in self
            .nodes
            .iter()
            .copied()
            .filter(|n| self.node_types.get(n) == Some(&NodeType::Source))
        {
            if !trial.is_faulted(s) {
                seen.insert(s);
                q.push_back(s);
            }
        }
        while let Some(n) = q.pop_front() {
            for e in &trial.edges {
                let (nb, ok) = if e.from == n {
                    (e.to, !trial.is_faulted(e.to))
                } else if e.to == n {
                    (e.from, !trial.is_faulted(e.from))
                } else {
                    continue;
                };
                if ok && seen.insert(nb) {
                    parent.insert(nb, e.id);
                    q.push_back(nb);
                }
            }
        }

        if !seen.contains(&target) {
            return ReroutePlan::failed();
        }

        // Walk back from target to a source, collecting breaker edges to close.
        let mut to_close = Vec::new();
        let mut cur = target;
        while let Some(eid) = parent.get(&cur).copied() {
            let e = trial.edges.iter().find(|e| e.id == eid).unwrap();
            if e.breaker.is_some() && !self.edge_closed(eid) {
                to_close.push(eid);
            }
            cur = if e.from == cur { e.to } else { e.from };
        }
        ReroutePlan {
            close: to_close,
            open: Vec::new(),
            success: true,
        }
    }

    fn edge_closed(&self, id: EdgeId) -> bool {
        self.edges
            .iter()
            .find(|e| e.id == id)
            .and_then(|e| e.breaker)
            .unwrap_or(true)
    }

    /// All node ids in the topology (sorted).
    pub fn node_ids(&self) -> Vec<NodeId> {
        self.nodes.iter().copied().collect()
    }

    /// Type of a node, if known.
    pub fn node_type(&self, id: NodeId) -> Option<NodeType> {
        self.node_types.get(&id).copied()
    }

    /// All edges in the topology.
    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }
}

/// A breaker reconfiguration plan produced by self-healing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReroutePlan {
    pub close: Vec<EdgeId>,
    pub open: Vec<EdgeId>,
    pub success: bool,
}

impl ReroutePlan {
    fn none() -> Self {
        Self {
            close: Vec::new(),
            open: Vec::new(),
            success: true,
        }
    }
    fn failed() -> Self {
        Self {
            close: Vec::new(),
            open: Vec::new(),
            success: false,
        }
    }
}
