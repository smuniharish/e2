# Kafka Engineering: implementation patterns, troubleshooting

Detail moved out of [SKILL.md](../SKILL.md) so the skill stays small enough to load in full. Read it when the task needs it.

## Implementation patterns

Create a durable, keyed topic and check its layout:
```bash
kafka-topics.sh --bootstrap-server "$BS" --command-config admin.properties --create \
  --topic orders.v1 --partitions 24 --replication-factor 3 \
  --config min.insync.replicas=2 --config retention.ms=604800000
kafka-topics.sh --bootstrap-server "$BS" --command-config admin.properties --describe --topic orders.v1
kafka-topics.sh --bootstrap-server "$BS" --command-config admin.properties --describe \
  --under-min-isr-partitions        # also: --under-replicated-partitions, --unavailable-partitions
```

Producer configuration for durable, ordered business events (Java client property names):
```properties
acks=all
enable.idempotence=true             # default; stated so conflicting settings fail fast
max.in.flight.requests.per.connection=5
delivery.timeout.ms=120000          # total retry budget per record
linger.ms=10                        # 4.0 changed the default from 0 to 5
batch.size=65536
compression.type=zstd
```

Transactional consume-transform-produce (Java): call `initTransactions()` once; per poll `beginTransaction()`, send outputs, `sendOffsetsToTransaction(nextOffsets, consumer.groupMetadata())`, `commitTransaction()`; on `ProducerFencedException` close the producer (a newer instance owns the `transactional.id`); on other `KafkaException` abort and rewind to committed offsets. The consumer uses `enable.auto.commit=false` and `isolation.level=read_committed`, as must downstream consumers.

Consumer group protocol configuration, lag inspection and offset reset with rollback are in [producers, consumers and delivery](producers-consumers-delivery.md) sections 3, 6 and 8.

## Troubleshooting

- Lag rising on all partitions of a group: consumers or the sink are slow; check processing time per batch, sink latency and consumer CPU before adding instances (instances above partition count stay idle).
- Lag rising on one partition: hot key, a poison record being retried or a stuck member; inspect the partition's assignment, current offset movement and record at the committed offset.
- Under-replicated partitions concentrated on one broker: that broker's disk, network or request handler saturation; compare `RequestHandlerAvgIdlePercent`, network processor idle and log flush latency across brokers.
- Controller problems in KRaft: `kafka-metadata-quorum.sh --bootstrap-server "$BS" describe --status` and `describe --replication` show leader, voters and follower lag.
