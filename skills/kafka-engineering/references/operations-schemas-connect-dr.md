# Operations, Schemas, Connect and DR for Kafka

Freshness: Apache Kafka 4.4 operations docs, Confluent Schema Registry (Confluent Platform current) and Debezium stable (3.x) documentation; last reviewed 2026-12. Re-check upgrade notes for every release you cross.

## 1. KRaft clusters

### Topology
- `process.roles=broker`, `controller` or `broker,controller` (combined). Combined mode is for development and small clusters; production uses dedicated controllers.
- Run 3 controllers (tolerates 1 failure) or 5 (tolerates 2). More voters slow commits without adding useful tolerance for most clusters.
- Configure clients and brokers to find the quorum with `controller.quorum.bootstrap.servers`; use `node.id` (in 4.4 `broker.id` is deprecated).

### Provisioning
```bash
CLUSTER_ID=$(kafka-storage.sh random-uuid)
kafka-storage.sh format --config controller.properties --cluster-id "$CLUSTER_ID" --standalone   # first controller
kafka-metadata-quorum.sh --bootstrap-controller ctl-1:9093 describe --status    # leader, epoch, high watermark, voters
kafka-metadata-quorum.sh --bootstrap-controller ctl-1:9093 describe --replication  # lag per voter and observer
```
Further controllers are formatted without `--standalone` and added as voters per the KRaft documentation for dynamic quorums. Store the cluster id with the infrastructure code; reformatting a disk with a different id makes the node unusable in that cluster.

### Upgrades
1. Read every upgrade note between current and target versions (removed configs, Java requirements: 4.x brokers need Java 17, clients Java 11).
2. Roll brokers and controllers to the new software one node at a time, waiting for under-replicated partitions to return to zero and the quorum to report all voters caught up.
3. Validate clients and run smoke tests at the old `metadata.version`.
4. Finalize: `kafka-features.sh --bootstrap-server "$BS" upgrade --release-version 4.4`. Metadata version downgrades are not supported when the new version changed metadata, so finalize only after the soak period.

### ZooKeeper clusters
Kafka 4.0 removed ZooKeeper. A ZooKeeper-mode cluster must first move to a bridge release (3.9 is the last) and complete the ZooKeeper-to-KRaft migration there, then upgrade to 4.x. Plan the migration as its own change with rollback points defined by the 3.9 migration guide; rollback is possible only before the migration is finalized.

## 2. Retention, compaction and storage
| Setting | Scope | Guidance |
|---|---|---|
| `retention.ms` / `retention.bytes` | Topic | Set from replay needs and legal limits; `retention.bytes` is per partition |
| `segment.bytes` / `segment.ms` | Topic | Smaller segments delete and compact sooner but create more files |
| `cleanup.policy` | Topic | `delete`, `compact` or `compact,delete` |
| `min.cleanable.dirty.ratio` | Topic | Lower to compact more often at more I/O cost |
| `max.compaction.lag.ms` | Topic | Upper bound on how long an uncompacted record may remain eligible; use for erasure deadlines |
| `delete.retention.ms` | Topic | How long tombstones survive (broker default 1 day); must exceed the longest full re-read |
| `message.max.bytes` / `max.message.bytes` | Broker / topic | About 1 MB by default; large payloads belong in object storage with a reference in the record |

Compaction never touches the active segment, so a topic with low write rate needs `segment.ms` to roll segments. Erasure on compacted topics requires a tombstone plus compaction plus tombstone expiry; erasure on delete-policy topics requires retention to elapse, which is why personal data should not be in long-retention topics unencrypted (crypto-shredding is a common pattern).

Disk sizing: bytes per day x retention days x replication factor x (1 + headroom, typically 0.3 to 0.5). Tiered storage moves closed segments to remote storage where supported and configured; verify the remote storage plugin's maturity before relying on it.

## 3. Schema Registry operations
Compatibility is configured globally and overridden per subject. The default is `BACKWARD`, which checks only against the latest version; transitive modes check all versions.
```bash
# Set compatibility for one subject
curl -s -X PUT -H 'Content-Type: application/vnd.schemaregistry.v1+json' \
  --data '{"compatibility":"BACKWARD_TRANSITIVE"}' "$SR/config/orders.v1-value"
# Test a candidate schema in CI before registering
curl -s -X POST -H 'Content-Type: application/vnd.schemaregistry.v1+json' \
  --data @candidate.json "$SR/compatibility/subjects/orders.v1-value/versions/latest"
```
Rules that keep evolution safe under `BACKWARD` with Avro: add fields only with defaults, delete fields only if they had defaults, never change a field's type or rename without an alias. Protobuf: never reuse field numbers; reserve deleted ones. JSON Schema compatibility depends on open versus closed content models; test it rather than assume.

Disable automatic registration in production producers (`auto.register.schemas=false`) so only CI registers schemas. Changing a subject to `NONE` to push through a breaking change is a coordinated migration, usually better done as a new topic version (`orders.v2`).

## 4. Kafka Connect
- Run distributed mode with `config.storage.topic`, `offset.storage.topic` and `status.storage.topic` replicated (RF 3); the config topic must have a single partition and be compacted.
- Manage connectors through the REST API (`PUT /connectors/<name>/config`) from version-controlled configuration; restart failed tasks with `POST /connectors/<name>/restart?includeTasks=true&onlyFailed=true`.
- Error handling for conversion and transformation failures: `errors.tolerance=all` with `errors.deadletterqueue.topic.name` (sink connectors) and `errors.deadletterqueue.context.headers.enable=true`; log with `errors.log.enable`. `errors.tolerance=all` without a dead-letter topic silently drops bad records.
- Source connectors can use exactly-once support when the worker sets `exactly.once.source.support=enabled` and the connector declares it; verify connector documentation.
- Secrets: use config providers (file, environment or vault plugins) instead of literal passwords in connector configs, which the REST API returns.

## 5. Debezium CDC (PostgreSQL example)
```json
{
  "connector.class": "io.debezium.connector.postgresql.PostgresConnector",
  "database.hostname": "orders-db", "database.port": "5432",
  "database.user": "${file:/secrets/cdc.properties:user}",
  "database.password": "${file:/secrets/cdc.properties:password}",
  "database.dbname": "orders",
  "topic.prefix": "orders-cdc",
  "plugin.name": "pgoutput",
  "slot.name": "debezium_orders",
  "publication.autocreate.mode": "filtered",
  "table.include.list": "public.orders,public.order_lines",
  "heartbeat.interval.ms": "10000",
  "signal.data.collection": "public.debezium_signal",
  "tombstones.on.delete": "true"
}
```
- Each connector needs its own `slot.name`; two connectors sharing a slot corrupt each other's progress.
- The replication slot retains WAL while the connector is down or slow; alert on retained WAL size and remove the slot when decommissioning (see `postgresql-engineering`).
- Heartbeats advance the confirmed position on low-traffic databases where only unmonitored tables change.
- Use incremental snapshots (signal table or Kafka signal topic) to backfill new tables without stopping streaming.
- Topics keyed by primary key with compaction give a table-state view; keep `tombstones.on.delete=true` so deletes compact away.

## 6. Security
Broker listener example with TLS and SCRAM:
```properties
listeners=INTERNAL://:9092,EXTERNAL://:9094,CONTROLLER://:9093
listener.security.protocol.map=INTERNAL:SASL_SSL,EXTERNAL:SASL_SSL,CONTROLLER:SSL
sasl.enabled.mechanisms=SCRAM-SHA-512
authorizer.class.name=org.apache.kafka.metadata.authorizer.StandardAuthorizer
allow.everyone.if.no.acl.found=false
```
Grant least privilege per application principal:
```bash
kafka-acls.sh --bootstrap-server "$BS" --command-config admin.properties --add \
  --allow-principal User:orders-projector --operation Read --topic orders.v1
kafka-acls.sh --bootstrap-server "$BS" --command-config admin.properties --add \
  --allow-principal User:orders-projector --operation Read --group orders-projector
kafka-acls.sh --bootstrap-server "$BS" --command-config admin.properties --add \
  --allow-principal User:payments-app --operation Write --operation Describe \
  --topic payments. --resource-pattern-type prefixed
```
Transactional producers also need `Write` and `Describe` on their `transactional-id` resource. In 4.4, OAUTHBEARER validation fails fast when expected audience or issuer settings are missing, and CIDR host patterns in ACLs require the `4.4-IV1` metadata version.

## 7. Cross-cluster replication and DR
MirrorMaker 2 runs on Connect (dedicated `connect-mirror-maker.sh connect-mirror-maker.properties` or as connectors in an existing cluster):
```properties
clusters=primary, dr
primary.bootstrap.servers=primary:9092
dr.bootstrap.servers=dr:9092
primary->dr.enabled=true
primary->dr.topics=orders\..*, payments\..*
replication.factor=3
emit.checkpoints.enabled=true
sync.group.offsets.enabled=true
dr.exactly.once.source.support=enabled
```
- With `DefaultReplicationPolicy`, remote topics are prefixed (`primary.orders.v1`); `IdentityReplicationPolicy` keeps names but makes active-active loops your problem.
- Checkpoints translate committed offsets between clusters; offsets are approximate, so consumers failing over must tolerate some reprocessing.
- Failover runbook: stop producers on the primary (or confirm it is lost), wait for or measure replication lag (the RPO), confirm translated group offsets in the DR cluster, repoint consumers, then producers; record measured RPO and RTO. Failback requires reverse replication and is a separate rehearsed procedure.
- Confluent Cluster Linking and managed-service replication preserve offsets differently; treat them as vendor features with their own guarantees.

## 8. Diagnostics runbook
| Check | Command or metric | Healthy |
|---|---|---|
| Quorum | `kafka-metadata-quorum.sh ... describe --status` | One leader, voters caught up |
| Active controller | `ActiveControllerCount` | Exactly one across the cluster |
| Offline partitions | `OfflinePartitionsCount` | 0 |
| Replication | `UnderReplicatedPartitions`, `UnderMinIsrPartitionCount` | 0 |
| Broker saturation | `RequestHandlerAvgIdlePercent`, `NetworkProcessorAvgIdlePercent` | Above about 0.3 |
| Leadership balance | `PreferredReplicaImbalanceCount`; fix with `kafka-leader-election.sh --election-type preferred` | Near 0 |
| Supported APIs | `kafka-cluster.sh api-versions` (4.4) | Matches client expectations |
| Group state | `kafka-consumer-groups.sh --describe --group g --state` | Stable, expected members |

Partition reassignment: generate with `kafka-reassign-partitions.sh --generate`, save the "current partition replica assignment" it prints as the rollback plan, review, execute with `--throttle` to limit replication bandwidth, `--verify` until complete (which also removes throttles). If the move overloads brokers, `--cancel` with the same reassignment file stops in-progress moves; partitions already moved stay moved until the saved assignment is executed back.
