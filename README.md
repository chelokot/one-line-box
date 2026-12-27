# One line box

https://github.com/user-attachments/assets/cbdb9fad-af44-49a2-88d5-691a3c9a0260

**Every frame of this video is one closed line that never crosses itself.** Nothing is drawn by hand and nothing is looked up: the line is a formula of the angle, computed live.

### [▶ Turn it yourself in the browser](https://chelokot.github.io/one-line-box/)

[The whole chat that made it](CONVERSATION.md) · [Films in full quality](https://github.com/chelokot/one-line-box/releases/tag/films) · [How sure is all of this?](#what-holds-and-how-sure-that-is)

The idea and the style belong to **[Tyler Foust](https://x.com/TylerFoust13)**, who draws such boxes by hand, as a single line ([site](https://www.tylerfoust.com/), [shop](https://www.etsy.com/shop/TFoust10)). This is a study of how his line works, made together with Claude Opus 5.6. None of his images are in this repository.

## Follow the line

![The box as one line, coloured from its beginning to its end](images/one-line.png)

Here the line changes its colour slowly from its beginning to its end. Start anywhere and follow it: it goes around the whole box and comes back to where it began.

Now look at where two different colours meet. That is the best trick in Foust's drawings. Somewhere the line has to get from one side of an edge to the other, and that would look like a bridge across an empty gap. **So it slips through where an edge behind passes under an edge in front.** That place is busy anyway, and nobody sees it happen.

## How a line becomes a box

1. **Cut the box out of paper, with a gap along every edge inside of it.** The faces come apart, but every gap is closed in one place, so all of it still hangs together. The border of that paper is one line.
2. **Hide the places where the gaps are closed** under the crossings, as Foust does.
3. **Let strokes grow from the border.** Every edge has its own row. Strokes follow the edges of the box, near ones are longer than far ones, and a row that slides behind another one shrinks until only its line is left.
4. **Let the strokes wobble into every place that is still empty**, until they meet.
5. **Give it a hand.** No stroke is straight and no two are the same. The line gets thicker at tips and bends, as it does in his drawings.
6. **Untangle.** Should two pieces of the line still cross, they swap partners and turn away from each other. That makes the line shorter every time, so it has to end, and it only ends when nothing crosses.

![Eight angles](images/angles.png)

## Not only boxes

![Box, stairs, triangle, star, spring and knot](images/shapes.png)

Any square bar that follows a path through space can be drawn, with any angles. The page has stairs, a triangle, a star, a spring and a knot. They are solid, so you see only their front sides. They are the newest part and turn less smoothly than the box.

## What holds, and how sure that is

| | |
|---|---|
| **One closed line** | **By construction.** The program never joins pieces. It walks around once and writes down the way. |
| **It never crosses itself** | **By construction, and tested.** The last step untangles any closed line, even a random scribble. 0 crossings in 38,000 boxes with all kinds of sliders and in 3,600 drawings of the other shapes. A formal proof is still to come. |
| **The box never jumps** | **Argued and tested, not proven yet.** Numbers that depend on the angle have [a type of their own](core/src/real.rs) that cannot be compared, so the layout can only take another way at eight named kinds of places. A [test](core/src/forks.rs) hunts for them and compares the line on both sides. In 3,653 hits it moved by 0.0000004 units at most, and the box is 500 wide. The untangling at the very end is not part of that argument. About 1 in 1,200 random boxes needs it. |
| **The other shapes** | **They do jump in places** while they turn, the knot most of all. |
| **Nothing undefined ever happens in the core** | **Proven**, with [Rattle](https://github.com/anthropics/rattle), for this exact code and any input. The proved program and the ordinary one gave the same line in 1,500 drawings, bit for bit. So did the page in 240. |
| **It looks like the box it should be** | **Measured.** Fill the small gaps between strokes and compare with the ideal figure: a typical angle matches by 88%, the worst of 800 by 79%. |

Not jumping is not the same as being slow. A stroke may appear within a small part of a degree, and in a film that can look like a flash.

A drawing takes about 7 ms for the box and 20 ms for the knot on one core of a laptop, and somewhat more in the browser.

## Is it as good as Foust?

**No.** A critic, trained on 25 of his other works, has to tell his box from mine. At 0.5 it would be guessing. It went from 0.94 for the first version to about 0.65. A blind judge, shown both without names, picked out his box in all nine rounds. Both saw older versions than this one, but some of the reasons are still true: his corners are filled to the very tip, and his hand is less regular.

## What is next

- Smoother turning for all shapes, and better corners and crossings at the angles that still look weak.
- Formal proofs that the line never crosses itself and never jumps, whatever the sliders say.
- More shapes, and whole scenes. **Imagine a 3D game where every frame is a drawing in a single line.**

## Run it

```sh
./build.sh                                     # everything, with an ordinary Rust compiler
build/one-line-box svg box.svg 322,-26         # one drawing
build/one-line-box film turn.mp4 turn 16.6667 60 1080
build/one-line-box check 0 10000               # crossings and gaps in random views
build/one-line-box fit 0 1000                  # the match with the ideal figure
(cd core && cargo test --release)              # crossings, jumps, all shapes
web/build.sh && python3 -m http.server -d build/web
```

It needs Rust, Blood 0.0.23, an x86-64 processor with AVX2, and ffmpeg with `libopenh264` for films. [`core/prove.sh`](core/prove.sh) builds the core together with its proof and explains what it wants from Rattle.

| | |
|---|---|
| [`core/`](core) | the formula: a view goes in, the points of the line come out. In Rust, proved with Rattle |
| [`core/src/solid/`](core/src/solid) | the layout for all shapes that are not a box |
| [`core/src/style.rs`](core/src/style.rs) | every number of the style |
| [`box/`](box), [`app/`](app) | films, pictures and measurements, in Blood |
| [`web/`](web) | the page |
| [`critic/`](critic) | the critic, and [where to see Foust's drawings](critic/SOURCES.md) |

Older versions: [`javascript`](https://github.com/chelokot/one-line-box/tree/javascript), with the first copy of one drawing, and [`rattle`](https://github.com/chelokot/one-line-box/tree/rattle), which grew ink cell by cell and had a proof that the line never touches itself, but jumped all the time.

## How it was made

In one long chat with [Claude Code](https://claude.com/claude-code) that began on 25 December 2026. I looked at the pictures, said what was wrong and drew on them in green and red. Claude wrote the code. **[Read all of it](CONVERSATION.md)**, with my exact messages, typos included, and pictures of every stage.
