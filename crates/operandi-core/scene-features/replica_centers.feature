# An Instancer keeps its copies in place after its mesh's center moved
# (duplication/replica_center.rs, REPC-Q01).
check: crate::replica_center::has_center_offsets
holds: an Instancer whose copies stay put when their mesh's center moves
