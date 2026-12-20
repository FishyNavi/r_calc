# r_calc

A small programming language with some flavor of math written in rust that of course does basic math and also lets the user define variables and functions, which can be used in making finite state machines and other interesting stuff. There are also graphs that let you sweep functions. That's shortly about what it is. 

It works by tokenizing input expression and building AST out of it and then recursively evaluating the output. 

## Some more about features
Evaluator:
* Reads `input.txt` and optionally `prelude.txt` paths of which can be given as arguments. Both are just joined together and they are split for the purpose of shared definitions in prelude.
* Handles basic math operators (+ - * / ^) and basic logic (== != < > <= >= & | !) with true being 1 and false being 0
* "Collapses" expressions by simplifying them as much as possible
* Handles variables `x = 1;` and user-defined functions `f(x, y) = x+y;` that can call other functions and recurse(1000 steps depth limit)
* Has some builtins like floor, mod and lazy if that only evaluates the chosen branch
* Somewhat handles errors and reports everything as message


Modes:

Theese can be set on the first line: eg. `mode:math;`
* full(default) - allows both arithemthic and logical operations
* math - arithmetic only
* logic - logic only
* stat:table - math and function sweeping. Prints rows
* stat:graph:w:h:l - the same, but the rows are plotted onto a graph. w,h define size of the graph in symbols and l defines the amount of intetemidate labels marking values on axes lines. If not passed, default value will be used.

Function sweeping

`f(x) dx start, end, step;` evaluates the expression for each value of x and displays it based on the chosen mode. The step can be negative for a reverse sweep, the bounds can be expressions, and the sweep variable can be any letter. An error in one row is shown for that row and the sweep continues.

Graph
* Each character is a 2x4 block of dots, and consecutive points are joined by Bresenham lines algorithm.
* Both axes get the same scale
* There can only be 1 curve.

Display
* The expression's syntax is highlighted which is fancy
 Small timer showing the execution time at the end

Unused stuff
* There's a variable with function trace, but its not displayed

## Build
Clone the repo, cd into it and run:
```bash
cargo build --release

```

## Run
Download the latest release, cd into the folder containing the extracted files and run:
```bash
./r_calc [input_path] [prelude_path]

```

If no arguments are provided, it reads expressions from `input.txt` and prepends `prelude.txt`. End statements and function definitions with `;`.


## Examples

There are some examples of things you can try. They are located at `examples/`

`preludes/` - some helper functions
* `basic_helpers.txt`: `abs`, `max`, `min`, `sign`, and `clamp`


* `bool_logic.txt`: `bool`, `xor`, `imp`, and `maj`


* `digits.txt`: `d`, `len`, and `sumd`


* `recursion.txt`: `fact`, `fib`, and `gcd`


* `11_detect.txt`: `run` (detects two consecutive `1`s in the first `n` digits) plus `d`, `t`, `o`, and `r`

example usage:
```bash
# input.txt:
fact(5);
fib(5);
gcd(12 , 18);

./r_calc input.txt examples/prelude/recursion.txt    
```

`input/` - some examples for graph plotting 
* `circle.txt`: circle
* `basic_stat.txt`: 1/x graph

example usage:
```bash
./r_calc examples/input/circle.txt
```

## Why does it look bad for me?
Some fonts also render empty dots on braille symbols :( which kinda makes it look like this: ![:(](img/image.png) this is bad and to enjoy the awesome braille graphs youll have to set a font that has normal braille symbols. Then it will look much better: ![:)](img/image1.png)

## Cool, but can it run doom?
It's Turing complete, but it's complicated..

In theory, if the depth cap is lifted a bit and some other small tweaks - yes. With recursive functions and ifs you can compute logic. Hovewer it's only a parser and the only way it can possibly work is processing separate frames, with given input and state then output both the frame and updated state. So practically it can't fully run it on it's own. I think the better and more possible thing that could be made in this language is a raycaster, which is not quite, but close enough to doom

## My plans on it
I want to add more stuff! It's a somewhat useless project, but for some reason it's fun to develop it. It started as a calculator, so i want to include more things that calculators have in it. The next thing i want to add aka. the first priority is plotting multiple functions and more freedom with that overall. Maybe it will even turn into a gui app, so it will be able to render graphs in 3d and more precisely.
