# ADR 0045: A collector frees objects that lead back to themselves

Status: accepted and implemented, 2026-12-22.

## Context

Objects are freed when their count of references reaches zero. Two objects that keep each other, such as a
parent and its child or the nodes of a ring, never got there: their memory leaked and their `drop` never ran
(ADR 0036, ADR 0037).

## Decision

- Counting stays, so most objects are still freed at once, and at the same moment as before.
- A collector finds the objects that only lead to each other. It runs when there are many more objects than
  after the last time, and once when the program ends. Nothing has to be written for it.
- The `drop` of each of them runs before any of their fields is released, so it sees whole objects. If a
  `drop` keeps one where the rest of the program can reach it, the program ends with a panic, as before.
- There is no weak reference. It can still be added for those who want an exact moment.

## Implementation

- Only objects whose class can lead back to itself, judging by the types of its fields, are watched. Those of
  other classes cost nothing more. A field of the type `any` or of an interface can hold any object.
- Watched objects are in a ring, whose links are before the object in memory: 16 bytes each.
- The collector counts how many references the watched objects, and the lists and maps they lead to, have
  from each other. What has more is in use by a variable, and so is all that it leads to. The rest goes. CPython
  works the same way.
- To find what a value leads to, it calls the function that releases it while `visit` is set. Then releasing
  only reports, so each type needs no other function.
- It first runs at 10000 watched objects, and then at twice or four times as many as were left. A single
  collection takes time in proportion to the objects, so the time for each new one stays about the same.

## Consequences

- When the `drop` of such an object runs is not exact. Take the object out of the ring, as in
  `child.parent = null`, where that matters.
- A program that only builds trees of small objects, which is the worst case, took 0.45 s instead of 0.27 s on
  the machine where this was written, without optimization. Other programs only pay for a check of `visit` in each release.
- Nothing is collected when a panic or `exit` ends the program, nor at the end of a program in C that uses a
  library written in Isimud.
- Each thread has its own collector, as no object is in two threads (ADR 0047).
