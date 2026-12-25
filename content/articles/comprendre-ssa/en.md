SSA form (*static single assignment*) is a way to represent a program inside a compiler. It rests on one rule: each name is defined exactly once.

## One value, one name

In source code, a variable can change:

~~~rust
let mut x = 1;
x = x + 2;
let y = x * 3;
~~~

In SSA, each assignment creates a name:

~~~text
x1 = 1
x2 = x1 + 2
y1 = x2 * 3
~~~

To know where `x2` comes from, just find its only definition.

## When paths meet

After a condition, the value depends on the path taken. A φ function then selects the right version.

![Two branches define x1 and x2, then a phi function merges them into x3.](ssa.svg)

## What it makes simpler

- **Constant propagation**: a known value stays known wherever its name appears.
- **Dead code elimination**: a pure value that is never used can disappear.
- **Avoiding repeated work**: two identical pure expressions can share a result, if the first computation always precedes the second.

## Back to the processor

A processor has neither φ functions nor unlimited registers. The compiler must therefore replace φ with copies and distribute values between registers and memory.

SSA form is one of the subjects of [RYVEX](/en/projects/ryvex/).
