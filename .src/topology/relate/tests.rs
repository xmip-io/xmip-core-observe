use std::collections::{BTreeMap, BTreeSet};

use configure::fixture::test_cluster;
use node::{NodeRole, Stage};

use super::{Member, handed, listed, relations};
use crate::health::Health;
use crate::snapshot::{HealthRecord, Snapshot};
use crate::topology::{Origin, Relation, TopologyLink};

/// The test cluster's members, each declaring what its file says, the
/// Storage nodes listed in the order the file names them, `renamed` giving
/// each its name.
fn cluster(renamed: &dyn Fn(&str) -> String) -> Vec<Member> {
    let mut place = 0;
    test_cluster()
        .nodes
        .iter()
        .map(|node| {
            let roles: Vec<NodeRole> = node
                .roles
                .iter()
                .filter_map(|word| NodeRole::named(word))
                .collect();
            let listed = roles.contains(&NodeRole::Storage).then(|| {
                place += 1;
                place - 1
            });
            Member::new(&renamed(&node.name), &roles, listed)
        })
        .collect()
}

fn root() -> String {
    test_cluster().scope()
}

/// Each relation as its two ends' names and what it is.
fn related(links: &[TopologyLink]) -> BTreeSet<(String, String, Relation)> {
    let name = |id: &str| id.strip_prefix("node/").unwrap_or(id).to_string();
    links
        .iter()
        .map(|link| (name(&link.from), name(&link.to), link.relation))
        .collect()
}

/// The members declaring `role`.
fn declaring(members: &[Member], role: NodeRole) -> Vec<&str> {
    members
        .iter()
        .filter(|member| member.declares(role))
        .map(|member| member.node.as_str())
        .collect()
}

/// The members serving `stage` and no other.
fn alone(members: &[Member], stage: Stage) -> Vec<String> {
    members
        .iter()
        .filter(|member| {
            Stage::ALL
                .into_iter()
                .filter(|one| member.serves(*one))
                .eq([stage])
        })
        .map(|member| member.node.clone())
        .collect()
}

/// The owner, 2026-12-05: *The major messaging takes place from external
/// TXs handled by Xmip going to external RXs*. Work is handed over
/// from stage to stage — each receiving node to the work-processing node,
/// which hands to each sending node — the node serving every stage keeping
/// its own. Every stage node also has configured access to Storage, even
/// before anything crosses it (ADR-0052, amendment 2026-12-15).
#[test]
fn roles_declare_storage_access_but_never_message_routes() {
    let members = cluster(&|name| name.to_string());
    let links = relations(&root(), &members, &Snapshot::new());
    let said = related(&links);
    let storing = listed(&members);
    let (primary, standbys) = (storing[0].node.as_str(), &storing[1..]);
    let mut expected: BTreeSet<(String, String, Relation)> = BTreeSet::new();
    for storage in &storing {
        for member in members.iter().filter(|member| {
            !member.declares(NodeRole::Storage)
                && Stage::ALL.iter().any(|stage| member.serves(*stage))
        }) {
            expected.insert((
                storage.node.clone(),
                member.node.clone(),
                Relation::HandsWorkTo,
            ));
            assert!(said.contains(&(
                member.node.clone(),
                storage.node.clone(),
                Relation::WritesInto
            )));
        }
    }
    let handed: BTreeSet<(String, String, Relation)> = said
        .iter()
        .filter(|(.., relation)| *relation == Relation::HandsWorkTo)
        .cloned()
        .collect();
    assert!(!expected.is_empty());
    assert_eq!(handed, expected);
    for (from, to, relation) in &said {
        let stores = storing
            .iter()
            .any(|one| one.node == *from || one.node == *to);
        assert!(
            !stores
                || matches!(
                    relation,
                    Relation::WritesInto
                        | Relation::HandsWorkTo
                        | Relation::CopiesTo
                        | Relation::Operates
                        | Relation::Monitors
                        | Relation::OperatesAndMonitors
                ),
            "{from} {} {to}",
            relation.name()
        );
    }
    for link in links.iter().filter(|link| {
        link.relation == Relation::HandsWorkTo
            && !storing
                .iter()
                .any(|storage| link.from == format!("node/{}", storage.node))
    }) {
        assert!(
            link.evidence
                .contains(&format!("through Xmip Storage, written into {primary}")),
            "{}",
            link.evidence
        );
    }
    for standby in standbys {
        let copied = (
            primary.to_string(),
            standby.node.clone(),
            Relation::CopiesTo,
        );
        assert!(said.contains(&copied), "{copied:?}");
    }
    for operating in declaring(&members, NodeRole::Operational) {
        for other in members.iter().filter(|other| other.node != operating) {
            let line = (
                operating.to_string(),
                other.node.clone(),
                Relation::OperatesAndMonitors,
            );
            assert!(said.contains(&line), "{line:?}");
        }
    }
    assert!(
        links
            .iter()
            .all(|link| link.origin == Origin::Configured && link.volume == 0),
        "configured until traffic crosses it"
    );
    let ids: BTreeSet<&str> = links.iter().map(|link| link.id.as_str()).collect();
    assert_eq!(ids.len(), links.len(), "each relation its own id");
}

/// Nothing reads a name: every node renamed — the receiving nodes given the
/// Storage nodes' names and the Storage nodes the receiving nodes', the
/// rest strings with no letters to read — draws the same relations, read
/// back through the renaming.
#[test]
fn a_renamed_cluster_is_related_the_same() {
    let members = cluster(&|name| name.to_string());
    let receiving = declaring(&members, NodeRole::Receiving);
    let storing = declaring(&members, NodeRole::Storage);
    let mut renaming: BTreeMap<String, String> = BTreeMap::new();
    for (one, other) in receiving.iter().zip(storing.iter()) {
        renaming.insert((*one).to_string(), (*other).to_string());
        renaming.insert((*other).to_string(), (*one).to_string());
    }
    for (at, member) in members.iter().enumerate() {
        renaming
            .entry(member.node.clone())
            .or_insert_with(|| format!("q{}z-{at}", 97 - at));
    }
    let back: BTreeMap<String, String> = renaming
        .iter()
        .map(|(old, new)| (new.clone(), old.clone()))
        .collect();
    let renamed = cluster(&|name| renaming[name].clone());

    let first = related(&relations(&root(), &members, &Snapshot::new()));
    let again: BTreeSet<(String, String, Relation)> =
        related(&relations(&root(), &renamed, &Snapshot::new()))
            .into_iter()
            .map(|(from, to, relation)| (back[&from].clone(), back[&to].clone(), relation))
            .collect();
    assert_eq!(first, again);
}

/// Two nodes keep their names and swap their roles: their relations swap.
#[test]
fn swapped_roles_swap_relations() {
    let members = cluster(&|name| name.to_string());
    let one = alone(&members, Stage::Receive)[0].clone();
    let other = alone(&members, Stage::Process)[0].clone();
    let swapped: Vec<Member> = members
        .iter()
        .map(|member| {
            let roles = if member.node == one {
                vec![NodeRole::WorkProcessing]
            } else if member.node == other {
                vec![NodeRole::Receiving]
            } else {
                member.roles.clone()
            };
            Member::new(&member.node, &roles, member.storage_place)
        })
        .collect();
    let swap = |name: &str| {
        if name == one {
            other.clone()
        } else if name == other {
            one.clone()
        } else {
            name.to_owned()
        }
    };
    let first = related(&relations(&root(), &members, &Snapshot::new()));
    let again: BTreeSet<(String, String, Relation)> =
        related(&relations(&root(), &swapped, &Snapshot::new()))
            .into_iter()
            .map(|(from, to, relation)| (swap(&from), swap(&to), relation))
            .collect();
    assert_eq!(first, again);
}

fn record(scope: String, health: Health, evidence: &str) -> HealthRecord {
    HealthRecord {
        scope,
        health,
        severity: if health == Health::Fine { 0 } else { 60 },
        evidence: evidence.to_string(),
        observed_unix_nanos: 7,
    }
}

fn configured_route(snapshot: &mut Snapshot, from: &str, to: &str) {
    snapshot.record_subscription(crate::Subscription {
        node: format!("{}/node/{from}", root()),
        name: format!("Configured route to {to}"),
        destination_nodes: Some(vec![to.to_string()]),
        filter: "configured test condition".to_string(),
        ..crate::Subscription::default()
    });
}

/// The configured words name the first listed whatever was promoted, an
/// idle work-processing node's hand-over says nothing is placed on it, and a
/// node that cannot reach Storage has troubled hand-overs, saying why.
#[test]
fn the_configured_primary_holds_through_a_promotion_and_a_line_says_its_ends_trouble() {
    let members = cluster(&|name| name.to_string());
    let storing = listed(&members);
    let (primary, standby) = (&storing[0].node, &storing[1].node);
    let [processing, receiving, sending] = [Stage::Process, Stage::Receive, Stage::Send]
        .map(|stage| alone(&members, stage)[0].clone());
    let (processing, receiving, sending) =
        (processing.as_str(), receiving.as_str(), sending.as_str());
    let mut snapshot = Snapshot::new();
    configured_route(&mut snapshot, receiving, processing);
    configured_route(&mut snapshot, processing, sending);
    let at = |name: &str, leaf: &str| format!("{}/node/{name}/{leaf}", root());
    snapshot.record_health(record(at(standby, "storage"), Health::Fine, "primary of 2"));
    snapshot.record_health(record(
        at(receiving, "storage"),
        Health::Done,
        "no Storage node answers",
    ));
    let serving = at(receiving, "ReceiveLocation/In");
    snapshot.record_health(record(serving, Health::Fine, "serving"));
    let links = relations(&root(), &members, &snapshot);
    let line = |from: &str, to: &str, relation: Relation| {
        links
            .iter()
            .find(|link| {
                link.from == format!("node/{from}")
                    && link.to == format!("node/{to}")
                    && link.relation == relation
            })
            .unwrap_or_else(|| panic!("{from} {} {to}", relation.name()))
    };
    let idle = line(processing, sending, Relation::HandsWorkTo);
    assert!(
        idle.evidence.contains("Work Process: Configured route to"),
        "{}",
        idle.evidence
    );
    assert!(
        idle.evidence.contains(&format!("written into {primary}"))
            && idle.evidence.contains(&format!("{standby}, a standby")),
        "{}",
        idle.evidence
    );
    let troubled = line(receiving, processing, Relation::HandsWorkTo);
    assert_eq!(troubled.state, Health::Done);
    assert!(
        troubled.evidence.contains("Receive: In")
            && troubled.evidence.contains("no Storage node answers"),
        "{}",
        troubled.evidence
    );
    assert!(
        links
            .iter()
            .all(|link| link.to != format!("node/{standby}")
                || link.relation != Relation::HandsWorkTo),
        "nothing is handed to the standby the snapshot says was promoted"
    );
}

#[test]
fn work_is_handed_from_each_that_receives_to_each_that_processes_and_on() {
    let members = cluster(&|name| name.to_string());
    let pairs = handed(&members);
    assert_ne!(pairs, [] as [(String, Stage, String, Stage); 0]);
    for (from, from_stage, to, to_stage) in &pairs {
        let serving = |name: &str, stage: Stage| {
            members
                .iter()
                .any(|member| member.node == name && member.serves(stage))
        };
        assert!(serving(from, *from_stage) && serving(to, *to_stage));
        assert_eq!(from_stage.next(), Some(*to_stage));
    }
    assert_eq!(handed(&[]), [] as [(String, Stage, String, Stage); 0]);
}

mod direct;
mod riding;
