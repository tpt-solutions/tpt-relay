// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) TPT Solutions

//! Grid topology + self-healing tests.

use tpt_relay_sim::{
    grid::{Edge, Grid, NodeType},
    BreakerState, MockIed, SimHarness,
};

fn sample_grid() -> Grid {
    let mut g = Grid::new();
    g.add_node(0, NodeType::Source);
    g.add_node(1, NodeType::Bus);
    g.add_node(2, NodeType::Bus);
    g.add_node(3, NodeType::Load);
    // Load 3 fed from bus 1 (primary) and from bus 2 via a normally-open tie.
    g.add_edge(Edge {
        id: 0,
        from: 0,
        to: 1,
        breaker: None,
    });
    g.add_edge(Edge {
        id: 1,
        from: 0,
        to: 2,
        breaker: None,
    });
    g.add_edge(Edge {
        id: 2,
        from: 1,
        to: 3,
        breaker: None,
    }); // primary
    g.add_edge(Edge {
        id: 3,
        from: 2,
        to: 3,
        breaker: Some(false),
    }); // tie (open)
    g
}

#[test]
fn load_is_energized_without_fault() {
    let g = sample_grid();
    let e = g.energized_nodes();
    assert!(e.contains(&3));
}

#[test]
fn fault_on_primary_bus_islands_load() {
    let mut g = sample_grid();
    g.fault(1); // bus 1 lost
    let e = g.energized_nodes();
    assert!(
        !e.contains(&3),
        "load should be de-energized when bus 1 faults"
    );
}

#[test]
fn self_heal_reroutes_via_tie_breaker() {
    let mut g = sample_grid();
    g.fault(1);
    let plan = g.self_heal(3);
    assert!(plan.success, "should find alternate path to load 3");
    assert!(plan.close.contains(&3), "tie breaker 3 should be closed");
}

#[test]
fn self_heal_fails_when_no_path() {
    let mut g = sample_grid();
    g.fault(0); // source lost entirely
    let plan = g.self_heal(3);
    assert!(!plan.success);
}

#[test]
fn mock_ied_trips_breaker() {
    let mut ied = MockIed::new("IED1");
    ied.set_breaker("BR1", BreakerState::Closed);
    assert!(ied.breaker("BR1").is_closed());
    ied.trip("BR1");
    assert!(!ied.breaker("BR1").is_closed());
}

#[test]
fn harness_advances_time_deterministically() {
    let mut h = SimHarness::new(0.001);
    assert_eq!(h.step(), 0);
    h.tick();
    h.tick();
    assert_eq!(h.step(), 2);
    assert!((h.sim_time_s() - 0.002).abs() < 1e-12);
}

#[test]
fn mqtt_contract_serializes_and_routes() {
    use tpt_relay_common::time::Timestamp;
    use tpt_relay_sim::mqtt_cell::{GridStateReport, MockCellularLink, UplinkMessage};
    let mut link = MockCellularLink::default();
    let msg = UplinkMessage::GridState(GridStateReport {
        substation: "SUB-A".into(),
        at: Timestamp::new(1_000),
        frequency_hz: 60.0,
        total_generation_mw: 100.0,
        total_load_mw: 98.0,
        energized_buses: 3,
    });
    link.publish(&msg).unwrap();
    assert_eq!(link.sent().len(), 1);
    assert_eq!(link.sent()[0].0, "tpt/relay/grid_state");
    // Round-trips through JSON.
    let back: UplinkMessage = serde_json::from_str(&link.sent()[0].1).unwrap();
    assert_eq!(back, msg);
}
