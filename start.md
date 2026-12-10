# A Discipline of Programming

The book turns “does my implementation work?” into “what must be true before this command so that every admissible execution meets the contract?” This guide follows Dijkstra's 1976 print edition, chapters 0–27. The chapter numbers match the book; the internal headings, examples, and questions are new.

## How to study

- **First pass (0–12):** Learn to name an observable state, work backward from a postcondition, and separate preservation from termination. When reasoning about a loop, state initialization, preservation, exit, and the variant explicitly.
- **Application pass (13–23):** For each algorithm, write two lines before looking at the code: what is already decided and what remains unresolved? Then ask what progress variable shrinks regardless of the chosen branch.
- **Design pass (24–27):** Compare a geometric boundary and a graph frontier. Both require an abstract object and a representation invariant; the details that make their updates safe are different.

## Lab: demonic choice

The graph is a tiny service retry policy. In state 0 the coordinator can retry or hand off; in state 1 it must finish; state 2 is a successful exit. No fairness rule forces the handoff.

![State 0 can retry itself or enter state 1; state 1 must proceed to exit state 2.](assets/guarded-retry.svg)

```text
do state = 0 -> state := 0
[] state = 0 -> state := 1
[] state = 1 -> state := 2
od
```

No enabled guard means normal exit for this loop. Each edge represents an enabled atomic choice; the model has no failed operations, exceptions, input events, or fairness. The contract accepts only exit state 2.

For a set S of states, one backward step F(S) includes an exit exactly when the postcondition accepts it. A non-exit is in F(S) exactly when all successors are in S. Iterate F from the empty set for total correctness (`wp`): after k iterations, the included states exit correctly in at most k−1 transitions, for k ≥ 1. In this finite graph, if every path exits, a path cannot repeat a nonterminal state (a cycle would allow infinite repetition), so the iteration eventually includes every total-correct state. Iterate from the full set for liberal correctness (`wlp`): a state is removed exactly when some bounded path reaches a bad exit. A possible infinite run alone does not remove it. F is monotone and both iterations stabilize on a finite lattice. These are finite-graph arguments, not a general decision procedure for unbounded programs.

On this graph total iteration is `000 → 100 → 110 → 110` while liberal iteration is `111 → 111`; rightmost bit is state 0. Deleting the self-loop (changing the retry policy) makes `wp` equal `111`. Changing the accepted postcondition to empty (changing only the contract) makes both results `000`: every state can reach a bad exit.

- [Python implementation](examples/guarded.py) and [Python tests](tests/test_guarded.py)
- [Rust implementation and tests](examples/guarded.rs)

The independent test oracle enumerates simple paths and recognizes repeated states. A repeated state supplies an infinite-run witness for total correctness; the sibling branches are still searched for a bad exit under liberal correctness. Exhausting all three-state graphs includes self-loops, disconnected states, nondeterministic branches and all possible exit sets and postconditions.

**Check yourself.** Is testing a scheduler that always selects the second enabled branch enough to certify total correctness? No. It proves at most behavior under that scheduler; one admissible infinite choice sequence refutes total correctness under the original specification. A new fairness assumption changes the contract and would need a new proof.

[Edition and run instructions](README.md)

## Ordering and partition lab

These operations distinguish two postconditions on permutations of the same inputs. **Next order** must produce the least arrangement strictly greater in lexicographic order, or leave the maximal arrangement unchanged. **Partition** only promises three contiguous regions relative to a pivot. It does not preserve order within a region. Use next order for systematic enumeration; use partition for grouping around a pivot without a full sort.

In the next-order routine, scan for the rightmost strict rise. The suffix after that pivot is already the largest arrangement of its multiset, so to obtain a larger arrangement the pivot or an earlier value must change. Changing the pivot keeps the longest possible prefix. Replacing it with the least larger suffix value, then reversing the still nonincreasing suffix, yields the least valid increment. Empty, single-value, and all-equal inputs have no strict rise and remain unchanged.

In the partition routine, `[0,lo)` is less than the pivot, `[lo,cursor)` equals it, `[cursor,hi)` is unknown, and `[hi,n)` is greater. A high swap decreases `hi` without advancing `cursor`: the incoming value needs its own classification. The unknown interval shrinks on every branch, and swaps preserve the multiset.

Try the initial list `[1,3,3,2]`. It advances to `[2,1,3,3]`. Partition around 2 returns half-open equal region `[1,2)` and array `[1,2,3,3]`. Each test suite compares the next order to independently enumerated lexicographic families for all 1,093 lists of length 0–6 over three symbols. It verifies partition boundaries and preservation for five pivots on each list.

- [Python ordering implementation](examples/ordering.py) and [Python ordering tests](tests/test_ordering.py)
- [Rust ordering implementation and tests](examples/ordering.rs)
