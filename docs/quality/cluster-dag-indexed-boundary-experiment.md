# Indexed-boundary DAG experiment

Work in progress. This is a bounded offline experiment, not a renderer path.
The existing grouping welds vertices by position and locks vertices shared
between groups or on the welded open source rim. The new diagnostic classifies
recorded reductions by invalid before/after indexed boundaries versus changed
boundaries, and separately checks whether changed directed edge multisets still
match bitwise in position, or in position plus raw joint/weight arrays. A match
is not proof of welding correctness or equality after arbitrary skinning; a
mismatch can include valid equivalent skinning with permuted influences.

The opt-in experimental builder locks endpoints of each exact indexed group
boundary, then refuses any replacement whose oriented indexed boundary differs
or is invalid. It retains original source-vertex indices; for one immutable
primitive, the same index refers to the same input joints and weights. It does
not inspect or optimize skinning weights and does not establish equivalence
between different indices or primitives. Rejecting a group keeps its input
clusters. Ordinary builders and strict `Certified -> Source` selection are
unchanged. Exact boundaries do not establish preservation of closed components,
interior geometry, absence of folds, GPU correctness, or screen-space error.

A synthetic cube-sphere test requires accepted reductions, checks every
accepted group's oriented indexed boundary after meshlet splitting, and checks
its cuts' provenance. The release study is pending. We will compare original
and experimental builders on the same three fixtures, poses and budgets; stop
with an explicit negative result if no non-source cut meets the diagnostic
conditions. No M1 performance claim will be made from shared CI timings.
