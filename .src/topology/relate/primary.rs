//! Client traffic follows the active primary; a standby is shown through
//! replication, not as another active client destination.

use crate::health::Health;
use crate::topology::{NodeKind, Origin, Relation, StorageStanding, Topology, link_id};
use node::NodeRole;

pub(super) fn access(topology: &mut Topology) {
    let mut stores: Vec<_> = topology
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Node && node.declared().contains(&NodeRole::Storage))
        .collect();
    stores.sort_by_key(|node| (node.place.is_none(), node.place));
    let mut active: Vec<&str> = stores
        .iter()
        .filter(|node| node.standing == Some(StorageStanding::Primary))
        .map(|node| node.id.as_str())
        .collect();
    if stores.iter().all(|node| node.standing.is_none())
        && let Some(first) = stores.first()
    {
        active.push(&first.id);
    }
    // A disconnected pair still has a configured replication path. During
    // an election neither end can report a current rate or direction.
    for link in topology
        .links
        .iter_mut()
        .filter(|link| link.relation == Relation::CopiesTo)
    {
        let failed = stores
            .iter()
            .any(|node| (node.id == link.from || node.id == link.to) && node.state == Health::Done);
        if failed {
            link.state = Health::Done;
        }
        if active.is_empty() || link.state == Health::Done {
            link.rate = 0.0;
            link.traffic = crate::topology::traffic::Traffic::default();
        }
    }
    let copying = topology
        .links
        .iter()
        .find(|link| link.relation == Relation::CopiesTo)
        .cloned();
    let storing = |id: &str| stores.iter().any(|node| node.id == id);
    topology.links.retain(|link| match link.relation {
        Relation::WritesInto if storing(&link.to) => active.contains(&link.to.as_str()),
        Relation::HandsWorkTo if storing(&link.from) => active.contains(&link.from.as_str()),
        Relation::CopiesTo if storing(&link.from) && storing(&link.to) => {
            active.is_empty()
                || (active.contains(&link.from.as_str())
                    && (link.origin != Origin::Configured || !active.contains(&link.to.as_str())))
        }
        _ => true,
    });
    // Only a single primary implies the replication source. With several,
    // preserve reported links without inventing replication between writers.
    let [primary] = active.as_slice() else {
        return;
    };
    let primary = *primary;
    if let Some(template) = copying {
        for standby in stores.iter().filter(|node| node.id != primary) {
            if !topology.links.iter().any(|link| {
                link.relation == Relation::CopiesTo && link.from == primary && link.to == standby.id
            }) {
                topology.links.push(crate::topology::TopologyLink {
                    id: link_id(primary, &standby.id, Relation::CopiesTo),
                    from: primary.to_string(),
                    to: standby.id.clone(),
                    origin: Origin::Configured,
                    volume: 0,
                    rate: 0.0,
                    progress: 0.0,
                    attempts: 0,
                    latency_ms: 0.0,
                    traffic: crate::topology::traffic::Traffic::default(),
                    evidence: format!("{primary} copies to {}", standby.id),
                    ..template.clone()
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot::Snapshot;
    use crate::topology::{draw, relate};

    fn member(place: usize) -> String {
        let cluster = configure::fixture::test_cluster();
        format!("node/{}", cluster.node(place).name)
    }

    fn configured() -> Topology {
        let cluster = configure::fixture::test_cluster();
        let members = [
            relate::Member::new(&cluster.node(1).name, &[NodeRole::Storage], Some(0)),
            relate::Member::new(&cluster.node(0).name, &[NodeRole::Storage], Some(1)),
            relate::Member::new(&cluster.node(2).name, &[NodeRole::Receiving], None),
        ];
        let snapshot = Snapshot::new();
        Topology {
            nodes: draw::members(&snapshot, &cluster.scope(), &members),
            links: relate::relations(&cluster.scope(), &members, &snapshot),
            ..Topology::default()
        }
    }

    fn client_ends(topology: &Topology) -> Vec<(&str, &str)> {
        topology
            .links
            .iter()
            .filter(|link| matches!(link.relation, Relation::WritesInto | Relation::HandsWorkTo))
            .map(|link| (link.from.as_str(), link.to.as_str()))
            .collect()
    }

    #[test]
    fn quiet_clients_use_the_configured_primary_and_replication_stays() {
        let mut topology = configured();
        access(&mut topology);
        assert_eq!(
            client_ends(&topology),
            [
                (member(2).as_str(), member(1).as_str()),
                (member(1).as_str(), member(2).as_str()),
            ]
        );
        assert!(
            topology
                .links
                .iter()
                .any(|link| link.relation == Relation::CopiesTo)
        );
        assert!(topology.links.iter().all(|link| link.volume == 0));
    }

    #[test]
    fn election_keeps_a_failed_replication_path_without_stale_motion() {
        let mut topology = configured();
        for node in &mut topology.nodes {
            if node.place == Some(0) {
                node.state = Health::Done;
            } else if node.place == Some(1) {
                node.standing = Some(StorageStanding::Finding);
            }
        }
        for link in &mut topology.links {
            link.rate = 42.0;
        }
        access(&mut topology);
        let mut copies = topology
            .links
            .iter()
            .filter(|link| link.relation == Relation::CopiesTo);
        let path = copies.next().expect("replication remains visible");
        assert_eq!(path.state, Health::Done);
        assert!(path.rate.abs() < f64::EPSILON);
        assert!(copies.next().is_none());
        assert_eq!(client_ends(&topology).len(), 0);
    }

    #[test]
    fn idle_client_links_survive_for_every_reported_primary() {
        let mut topology = configured();
        for node in &mut topology.nodes {
            if node.place.is_some() {
                node.standing = Some(StorageStanding::Primary);
            }
        }
        access(&mut topology);
        assert_eq!(client_ends(&topology).len(), 4);
        assert!(topology.links.iter().all(|link| link.volume == 0));
        assert!(
            topology
                .links
                .iter()
                .all(|link| link.relation != Relation::CopiesTo)
        );
    }

    #[test]
    fn the_reported_primary_overrides_order_without_creating_traffic() {
        let mut topology = configured();
        for node in &mut topology.nodes {
            node.standing = match node.place {
                Some(0) => Some(StorageStanding::Standby),
                Some(1) => Some(StorageStanding::Primary),
                _ => None,
            };
        }
        access(&mut topology);
        assert_eq!(
            client_ends(&topology),
            [
                (member(2).as_str(), member(0).as_str()),
                (member(0).as_str(), member(2).as_str()),
            ]
        );
        assert!(topology.links.iter().all(|link| link.volume == 0));
        let copied = topology
            .links
            .iter()
            .find(|link| link.relation == Relation::CopiesTo)
            .expect("configured replication");
        assert_eq!(
            (&*copied.from, &*copied.to),
            (member(0).as_str(), member(1).as_str())
        );
    }
}
