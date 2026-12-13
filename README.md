# r_calc

A slightly more than basic calculator written in rust that does basic math and also lets the user define variables and functions, which can be used in making finite state machines and other interesting stuff. That's shortly about what it is. 

It works by tokenizing input expression and building AST out of it and then recursively evaluating the output. 

There's also kind of language, that has contitions, loops and bool logic. Everything you need actually. 

## Build

```bash
cargo build --release

```

## Run

```bash
./r_calc [input_path] [prelude_path]

```

If no arguments are provided, it reads expressions from `input.txt` and prepends `prelude.txt`. End statements and function definitions with `;`.


## Preludes

Preludes are `.txt` files of helper functions prepended before your input.

* `basic_helpers.txt`: `abs`, `max`, `min`, `sign`, and `clamp`


* `bool_logic.txt`: `bool`, `xor`, `imp`, and `maj`


* `digits.txt`: `d`, `len`, and `sumd`


* `recursion.txt`: `fact`, `fib`, and `gcd`


* `11_detect.txt`: `run` (detects two consecutive `1`s in the first `n` digits) plus `d`, `t`, `o`, and `r`



You'll have to specify prelude path if you want to use one of examples 
