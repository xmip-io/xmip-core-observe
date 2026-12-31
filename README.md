# xmip-core-observe

Observation: what is happening now, and what is unhealthy. What the message
path writes lands in a `Snapshot` over the scope tree, with its activity and
history, and the operator boundary in `xmip_operate.h` reads that snapshot
and nothing else (ADR-0027 clause 6).

Observation is near-real-time and never synchronous: Receive, Process and
Send never wait for it. It is not the durable record — audit is.

`Publication::beneath` projects a gathered publication onto one node or scope
through the execution tree's scope rule. Reports use it to read the selected
cluster's published figures without including another node or querying a local
node with the same name.

Health is a mood — Fine, Paused, Working, Stressed, Exhausted, Done, with
Holding the rollup a parent shows (ADR-0041) — and `Health` is where each is
named once: its word (`word`, and `named` back from it), the name of the
color a surface paints it in (`color`; the paint stays the surface's), what
a parent shows over it (`rolled`: Fine or Holding), and the worst-first order
every reader returns records in (`Standing`: the worse mood, then the higher
severity, then the scope). `Counted` is what a count counts, with its word
and the kind each stage of the message path counts (`at`).

## The publication

Topology includes conditional direct receive-to-send hand-overs from published
Send Port subscriptions and their expanded groups. A Work Process is optional;
the link retains the configured filter and carries no invented traffic.
Only published destination-node bindings establish message routes. Missing
metadata never creates a role-based mesh or a same-named-port fallback.
The filters still express configured conditional paths, not measured traffic.
The consumer reports committed hand-overs by publisher. The cluster uses
these counts even for groups spanning nodes. Without receiver evidence,
only a uniquely placed destination can use the Subscription pickup count.
Cluster assembly shares one health-scope index. Its window reuses drawing bindings
while the configuration and record scopes are unchanged, reading live moods and
evidence each time. Changes to cluster scope, members, roles, Storage placement,
capability declarations, endpoints or Subscription names rebuild those bindings.
External layout adapts to dense sides with multiple columns inside the unit
square. These rules do not recognize cluster names or cluster types.
MRE (15 incoming and 20 outgoing machines) and SRE (one message
server with separate storage) exercise these rules through configuration-only
previews in the System Tests.

A publication is a snapshot as the file a surface reads: `Publication`
writes it (`whole`: every count at the scope it was recorded at, so a
reader sums what is beneath any scope — a roll's file and a node's alike) and reads
it back, with the records, the counts, how its cluster is named for a person
(`Naming`, under `[cluster]`: the short name the cluster's file declares and
the file, where the publisher knows it; ADR-0028, amendment 2026-11-28),
what the run was started with (`Run`) and the communication topology (`topology`: its nodes, links and their
words, each value's `word` and the `name` a person reads it by). What moved
is `topology::window::Window`'s, which the publisher keeps and no surface
computes: over its earlier readings of the last thirty seconds it states on
each drawing every link's rate and every drawn thing's activity, per
second — the most of the Streams, Journeys or Messages counted on a stage
of the message path (`node::Scope::stage`) at and beneath it, never a test's
gauge beneath a node, the cluster's beneath its nodes, or the more of what
its links carried in or out — zero where nothing moved, a figure that fell measured from its
fall, and a clock that steps back starting the window over (ADR-0052,
amendment 2026-11-10). It keeps about one reading a second in the
drawing's own order and reads a round in one pass; the module's timing
program (`tests/measured`, run alone at landing) holds a drawing of 1,201
things, 3,000 counts and 1,000 links under a millisecond. `Publication::write` writes
it whole or not at all, by `publication::write_atomic`, the one writer of
every file a surface reads a publisher's state from. A reader showing many
publishers as one merges them here once: `Snapshot::merge`, every table,
and `Topology::merge`, a node's own drawing winning for itself and what is
beneath it but for a mood the reader holds worse, and its links where
either end is its own (ADR-0052, amendments 2026-11-11); `merge_each`
merges every node's drawing through one index, and `merge` is its
one-drawing case. What no node can say of itself, the rollup at
`<cluster>/node` — the worst leaf beneath every node, one point below it —
is `rollup::nodes`, which the System Tests' cluster process and the runtime's
gatherer (`runtime::plane::gather`) call alike (ADR-0052, amendment
2026-11-13). A snapshot keeps each record by its scope and each count by
its scope and what it counted, read from the record, never a copy of the
scope beside it as a key. A reader asking of many scopes at once searches a
snapshot's records ordered by path once, segment by segment, so what is
beneath a scope is one run of them: `snapshot::Beneath`, finding what
`Snapshot::health` finds, a node's run borrowed and never copied, and a
node's stages read in one pass over it. The drawing and the relations read
through it and write each text once, into the drawn thing that keeps it
(`topology::draw::joined`), and `merge_each` finds an id by a hash of its
own, so a gatherer's view of a cluster drawing 176 things is assembled
within a millisecond (ADR-0052, amendment 2026-11-14).

## The topology

Where the work at
a scope came from and went is said here once too, `topology::from_to`, for
every surface (`xmip_publication_from_to_v1`), and only where a scope
carries traffic: a node's over the lines that carry Messages, what is
beneath a Receive Location, a Subscription or a Send Port that one's, and
nothing else beneath a node (`FromTo::beneath`; ADR-0052, amendment
2026-12-09). The topology is drawn
here too, once for every publisher (ADR-0052, amendment 2026-09-30):
`topology::draw` draws a cluster, its nodes — each saying the roles it
declares and, a Storage node, its place in `[storage] nodes` — their
declared or reported stages, each box where its stage begins first among
the kinds it holds, `<node>/ReceivePort`, or `<node>/ReceiveLocation`
where its Locations have no Port, and an endpoint at its own scope for
each Receive Location, Subscription, and Send Port or Send Location of no
Port (`draw::endpoint`; ADR-0027, amendment 2026-12-09), each Fine or
Holding over its worst leaf and still until a window states what moved, a
stage measured beneath every kind on it; `topology::party` adds the
Parties on each side a stage
faces — each Party a Send Port names as the one it delivers to by its name,
over the Ports delivered to it (ADR-0052, amendment 2026-12-09), and where
a publication cannot say which Party an endpoint faces, one facing each
node on each side over the rest, labelled *TX-Party 1, 2, …* sending in and
*RX-Party 1, …* delivered to, numbered per side in the order the nodes
stand — linked with what the stage counted. The System Tests' roll and a running node (the
runtime's `Running::publication`, which `xmip-service` writes) both draw
through them, and each states its drawing over a window of its own.
Where a binding names an external machine, `party::facing_with` draws that
machine over its bound endpoints on either side, with its associated Parties
on the second line of its label (ADR-0052, amendment 2026-12-15).

The cluster's message routes come from published Subscription destination
bindings, through `topology::relate`. Neither roles nor matching port names
establish a route. Configured routes remain visible when idle, including direct
Receive-to-Send routing and Work Process outputs. Storage relationships follow
the configured membership and primary election. Each message-path node keeps read and write links
to the active primary, including processing-only and combined-stage nodes.
`relate::primary` uses the reported primary, falling back to configured order;
standby client links are omitted, while replication remains visible.
Measured storage traffic stays on these physical links. `relate::carried` adds
storage diagnostics to route evidence without supplying Journey counts or rates.
Every link is named by one rule,
`topology::link_id(from, to, relation)`, so a configured relation and the
traffic observed over it merge into one line, configured and observed
(`Origin::joined`). Where each thing stands on the map is
`topology::layout`, computed by the reader (`xmip_publication_layout_v1`),
the Reference Environment map's order: TX-Parties, receiving, work
processing, sending, RX-Parties left to right on the path, the
work-processing node centered down it; the operation band on top; a node
serving more than one stage in the combined lane of its own below the path;
and Xmip Storage at the bottom, the support beside the path, each
Storage node in the middle of an equal share of the row, the primary first
— the Storage node reporting itself the primary as it runs
(`StorageStanding`), else the first listed, else the first declared — and
its standbys to its right; never by traffic, never by a name.
Its tests hold the Reference Environment to the map — the bands top to
bottom, the columns, the stage hand-overs and primary storage access — a
renamed cluster to the same bands and columns, swapped roles to swapped
places, and the Reference Environment's lines clear of unrelated nodes.
Where the regular grid falls short, a bounded search adjusts spacing
while keeping the path columns fixed. It keeps the original layout if
the search exceeds its budget or cannot clear every line.
A node's throughput over time is `Curve`, the history file, and the
recent items beneath a scope are `Recent`, the activity file; each is
written and read here, as a publication is. What a reader does not know it
decides here once — an unknown mood
shows as Stressed, an unknown counted kind is skipped. Where a node
publishes its capability, and how that record reads back, is `capability`,
over `xmip-core-node`'s `Capability`.

## What a publication carries for the operator's views

A publication also carries the Subscriptions its nodes route by
(`Subscription`: its configured name, filter, destination, the file and the
entry it is configured in, whether it is paused, what it picked up and what
it holds; ADR-0013, amendment 2026-09-30), kept by node and name
(`Snapshot::record_subscription`), and the Event subscriptions its nodes'
hubs hold (`EventSubscription`; ADR-0065, amendment 2026-09-29), kept by node
and number (`Snapshot::record_event_subscription`). Both say active or
paused in `PauseState`'s words. It carries too the oldest Messages each
node's Dead Message Queue keeps (`XmipDeadMessage`: node, Message, place, Receive
Location, time, gate verdicts, promoted properties and every Subscription's
decline; ADR-0052, amendment 2026-10-01), kept by node and place
(`Snapshot::record_dead_message`), as `[[dead_messages]]`; and, for every
Send Port a node sends, the Messages that failed waiting in its queue now —
how many, zero where none, whether one blocks its sequence, and the oldest
with why — apart from the last that failed there since the node started,
which is history (`XmipFailedMessages`: node, Send Port, `count`, `blocked`, each
`XmipFailedMessage`'s identifier, place and reason, and `last_failure`;
`runtime-model.md` section 13), kept by node and Port
(`Snapshot::record_failed_messages`), as `[[failed_messages]]`; and, for
every Work Process a node runs, its newest Instances — each running,
waiting, failed, dismissed or completed, what it waits for and until when,
its Correlation keys, its code, why and the Journey that failed it, its own
values, when it started and stopped, and its history of Messages — and
the Messages that failed in its queue (`WorkProcessInstances`,
`WorkProcessInstance`, `InstanceHandled`; `runtime-model.md` section 22;
ADR-0066, amendments 2026-11-25 and 2026-12-08), kept by node
and Work Process (`Snapshot::record_work_process_instances`), as
`[[work_process_instances]]`. A snapshot
is read and never acted on: an operator's act on any of them is asked at a
node's door and reaches its node through Xmip Storage (ADR-0014, amendment
2026-11-13).

**An action belongs to the type of an object** (ADR-0052, amendment
2026-12-09), and the type implements the trait that declares its actions,
`Actionable`. The trait, the types and their actions, their kinds and
typed identifiers, the preview, `Order` and `Act` are `xmip-core-action`'s,
a repository of their own since 2026-12-09: acting is no observation. What
a node publishes implements the trait here, where it is declared
(`actionable`): a Message in a Dead Message Queue, Replay where it has no
Journey; a failed Message by its Journey, Resume and Dismiss; a
Subscription, Pause and Resume; an Event subscription, Pause, Resume and
Remove. A node, a stage, a Receive Location, a Work Process and a Send
Port are paused and resumed by their own types there, each at the door of
the node that runs it (ADR-0014, amendment 2026-12-09); which of them a
scope is, is read here once by its place beneath its node, `held`, for
every surface that asks a door and for the node that takes the act.

## Scopes, the clock and the surfaces

A scope is a Xmip uniform resource identifier (URI), and the tree is its path (ADR-0027 clauses 3 and 4):
the snapshot and the activity log answer at and beneath a scope by
`xmip-core-node`'s one rule, `node::Scope::contains`.

A record is stamped by `observe::now_unix_nanos`: the estate's one clock,
`xcore::SystemClock`, in the unit a record and `xmip_operate.h` carry —
nanoseconds since the Unix epoch as an `i64`.

These are written once, here, and nowhere else. The runtime's cdylib
forwards each to the surfaces over `xmip_operate.h` sections 7 and 8 — a
publication and a curve are read by the runtime and handed over as the
header's values —
and `Xmip.Surface`, the PowerShell module and the GUI call those exports
rather than keep a copy; the System Tests write and read their files through
`Publication` (ADR-0052, amendments 2026-09-24).

## Pressure, and the moods said from it

What a node bounds — each pool's threads, the Send pool's places, the
Work pool's turns, each lane's carries and byte budgets — is read as a
`Pressure` (`pressure`; ADR-0076 clause 1): what it holds, its most, the
work waiting for room and how long the oldest has waited, in a `Unit` of
threads, places or bytes, published as four figures at
`<node>/pressure/<resource>` (`Pressure::counts`). Ten `Counted` kinds
name them and the Ledger's sync time and the room left where Xmip Storage
keeps its files beside them: `threads`, `threads_most`, `places`,
`places_most`, `held_bytes`, `held_bytes_most`, `waiting`, `waited_ms`,
`sync_us` and `room_bytes` (`Counted::PRESSURE`). Summed beneath a scope,
a time is the longest and room the least (`Counted::rollup`, which
`Snapshot::measure` reads by). A time is written for a person once,
`pressure::said`, which advice uses too.

Three kinds after them are no pressure (ADR-0072, amendment 2026-12-09):
`latency_us`, the median from a document's drop to its arrival over a Send
Port's latest sends, published at the Port and drawn on the link a node
delivers to a Party over (`TopologyLink::latency_ms`); and `stored_bytes`
and `growth_bytes_per_hour`, what the node's own Xmip Storage keeps in its
files and how fast it grew since the node started, at `<node>/storage`. A
figure's value is written for a person once, `grouped` — `1,234` — which
every surface and the Reports read from a publication call.

The mood is `pressure::sustained`'s (clause 2): Fine while nothing waits
for room, Working while work waits and the resource keeps up, whatever
its queue holds; Stressed where, across the window, what waits never
cleared, ends no smaller than it began and the oldest wait spans the
window; Exhausted where it is Stressed and holds `exhausted_share` of its
most. Never depth alone. `Sustained` keeps at most 64 readings of each
resource across the window, which the publisher keeps from one
publication to the next, as it keeps the topology's `Window`; the window
and the share are `Limits`, the node's `[tuning] pressure_window` (a
minute) and `exhausted_share` (ninety), whose defaults and reasons are
`pressure::WINDOW` and `EXHAUSTED_SHARE`.

## Advice

`advice` is the one shape every subject's advice takes: where it
concerns, a sentence a person reads, and the figures it was read from.
Nothing advised is refused. Nothing calls it yet: no node publishes
advice and no surface shows it. `advice::step_cost` says what a
step costs per Message and what would do the same work for less. Advice
on a Receive Location that carries one Stream at a time, how many wait
behind it and that a Correlation would spread them (ADR-0024 and
ADR-0066, amendments 2026-10-22), is decided, not built. ADR-0076 clause
4 moves both to `xmip-core-diagnose`, beside the capacity advice; decided,
not built.

## What an operator's own monitoring reads

A figure is what an exporter writes of a snapshot (`figure`): its name
segment by segment, its unit, a line saying what it is, whether it is a
level (`Kind::Gauge`) or a count over its window (`Kind::Window`), and
its points, one per scope. `FIGURES` is every one — `xmip.health` (a
mood by its rank, `Health::rank`, `fine` 0 to `holding` 6, its word
beside it), `xmip.health.severity`, and one per `Counted` kind named by
its word, each pressure kind a level — and a figure's description is its
meaning wherever it is shown, the line an exporter writes and a surface's
tooltip (`Figure::of`). `Reading` reads a snapshot for an export in one pass: its
scopes once each, in order, and each figure's points knowing which scope
they are of (`Point::at`), so an exporter writes a scope's text once.
Each exporter is a technology mounted beside this crate's source, which
is why that source is `.src` (ADR-0049), and each writes the same figures
in its own format:

| Technology | What it does |
| --- | --- |
| [`otlp`](https://github.com/xmip-io/xmip-core-observe-otlp) | OpenTelemetry metrics, Protocol Buffers over the OpenTelemetry Protocol (OTLP) on HTTP, pushed on every change from a thread of its own |
| [`prometheus`](https://github.com/xmip-io/xmip-core-observe-prometheus) | A scrape endpoint in the text exposition format 0.0.4, rendered at each scrape from the last snapshot |

`doc/architecture/observability-model.md` sections 6 and 7 govern it, and
`architecture.toml` names the technologies.
