# One line box

A program that draws a rectangular box as **one closed line that never crosses itself**, from any angle, and then turns it. **The line never jumps**: it is a continuous function of the angle.

![The box turning, every frame is a single line](images/turn.gif)

The idea and the style belong to [Tyler Foust](https://x.com/TylerFoust13), who draws these by hand ([site](https://www.tylerfoust.com/), [shop](https://www.etsy.com/shop/TFoust10)). This is a study of how his line works. None of his images are in this repository.

![One drawing up close](images/hero.png)

**[Turn it yourself](https://chelokot.github.io/one-line-box/)** in the browser, on a phone too. Full quality films are in the [releases](https://github.com/chelokot/one-line-box/releases).

## Why it never jumps

There is no grid, no search and nothing that is remembered from the frame before. The line is one formula of the angle, about a thousand lines of it, and it is built so that a jump has very few places to hide:

1. **Numbers that depend on the angle have a type of their own**, `Real` in [`src/real.rs`](src/real.rs). The compiler lets you add, multiply, take the smaller one or fade from one to another. All of that is continuous. It does not let you write `if a < b`.
2. **There is one exception, and it has to say its name.** A program that draws a box must decide some things, for example which faces look at you. Every such decision goes through one function and names the *wall* it stands at. There are 14 kinds of walls. Anywhere else the line cannot jump, because nothing there can.
3. **At each wall both sides draw the same line.** A stroke that appears has zero length at that moment. A face that turns away looks like a line, with all four corners on it. [`src/walls.rs`](src/walls.rs) has such a reason for each of the 14, in words.
4. **A test goes looking for the walls** and does not believe the words. It turns the box from random angles until a decision of a chosen kind changes, closes in on that place until the two views are less than 0.0000000000001 radians apart, and walks along both lines at the same speed. From there it looks for a wall of another kind and goes back and forth between the two with smaller and smaller turns, because the rarest jumps are where two walls meet. **In 99,713 hits the two lines were never more than 0.00000008 units apart**, on a box about 500 units wide. Of the 14 kinds it hit 13. The last one, two channels that open in the same place, never came up.
5. **Round corners cannot add a jump.** Every point of the final line is the average of the sharp line a bit before and after it, and averages of near things are near.

Points 1, 2 and 5 are proofs, the first two checked by the compiler. Point 3 is an argument for each wall and point 4 is a very hard test of it, not a formal proof. The test earned its place: it found more than a dozen real jumps, and all of them are gone. The rarest one showed up once in 88,626 hits, when I already believed that there were none. That is why the test now walks to the places where two walls meet. With that jump put back, the test now fails at two kinds of walls instead of by one lucky hit.

**Not jumping is not the same as being slow.** When a channel opens, the strokes around it make room within a small part of a degree. A second test hunts for the fastest place it can find. In half of 20,000 short turns nothing moved faster than 442 units per degree, in nine out of ten nothing faster than 2,851. The fastest place of all moved at 59,486, which on film looks like a stroke that was not there a frame ago.

Before and after, with a checker that knows nothing about walls ([`critic/jumps.py`](critic/jumps.py)). It turns the box by 0.3 degrees and halves the step up to twelve times wherever something still moves by more than 2 units:

| Steps that still move after twelve halvings | the version with the grid | now |
|---|---|---|
| by more than 2 units | 48 of 48 | 3 of 800 |
| by more than 5 units | | 0 of 800 |
| by more than 10 units | 31 of 48 | 0 of 800 |
| the most | 30.5 units | 3.9 units |

The three that are left are such fast slides. A jump stays as big as it is, no matter how close you look. These get smaller with every halving: 3.9 units, 2.1, 1.1, 0.6, 0.3 and so on, down to the 0.01 that the drawing is written with.

## Is it really one line?

**One closed line: always.** The program never collects pieces. It walks once around the box, turns into every channel and comes out again, and writes down the way.

**It never touches itself: measured, not proven.** In 1,000,000 random views the line crossed itself zero times, and the narrowest gap was 1.84 units from middle to middle. In 99.9% of them it was at least 2.76. The pen is 1.56 units wide, so there was white between any two strands every single time. The box is about 500 units wide.

An earlier version had it the other way around. It grew ink cell by cell and [a proof in Rattle](https://github.com/chelokot/one-line-box/tree/rattle/kernel) guaranteed that the border was one line that never touches itself, but it jumped all the time and was six times slower. That version is at the tag [`rattle`](https://github.com/chelokot/one-line-box/tree/rattle).

## Does it draw the right thing?

Behind the drawing there is a solid figure: a box made of square bars, with a gap along every edge where both faces are turned the same way. How thick the bars are and how wide the gaps is fitted to one of his drawings, which matches the figure at 86%.

To compare a line with a solid figure, fill the short gaps: every white point becomes black that lies on a straight piece, shorter than some length L, between two black points. Then divide the black that both pictures share by the black that at least one of them has.

**For every rotation that I looked at there is an L with which the fit is above 75%.** @@FITS@@

![The line, the same line with its short gaps filled, the figure, and the difference](images/figure.png)

The part of the program that judges this, [`src/goal.rs`](src/goal.rs), builds the figure and fills the gaps by itself, without the code that draws. The measurement is not a proof: between the angles that I looked at there are others.

Two things made most of the difference. Channels are as wide as the gaps of the figure and lie where the gaps are, also when a face looks thin. And every row of strokes knows which bars are its own: it reaches across a narrow gap to a bar that nobody else covers, but not to one that the outline takes care of.

## Where the line goes

![Twelve angles](images/twelve-angles.png)

Imagine the box cut out of paper. A channel runs along every edge inside of it, so that the faces come apart, and every channel is open to the outside in exactly one place. The border of that paper is one line.

The question is how to get from one side of an edge to the other without a visible seam, and Foust's answer is the best trick in his drawings: **the line slips through where an edge behind passes under an edge in front.** That place is busy anyway. Here the rows of strokes in front run on through the crossing without losing a beat, and two short parallel lines along the edge behind carry the line across.

The rest of the hand is read off his drawing:

- Every stroke bends once. Its first half runs along the edges that go away from the face behind it, its second half along the face.
- At a corner one row wins and runs to the very tip. The other one starts right behind it.
- Strokes in front are longer than strokes behind, and as long as the bar of the figure is wide.
- Strokes, channels and closings only ever grow and shrink. Nothing appears at its full size.

| File | |
|---|---|
| `real.rs` | numbers that cannot jump |
| `frame.rs` | the box as the eye sees it, and where edges cross |
| `channel.rs` | the channels, where each opens and where it ends |
| `row.rs` | how the strokes of a row stand and lean |
| `outline.rs` | the walk around it all |
| `round.rs` | round corners |
| `style.rs` | every number of the style |
| `walls.rs`, `order.rs`, `measure.rs` | the tests |
| `goal.rs` | the figure, and how well the line covers it |
| `paint.rs`, `film.rs`, `web.rs` | pictures, films, the page |

## Speed

| 1080p frame, one core | |
|---|---|
| JavaScript | 490 ms |
| Rust with the proven grid | 10 ms |
| now | @@MS@@ ms |

## Is it as good as Foust?

**No.** 

- **A trained critic** learned his hand from 25 of his other works and has to tell small patches of his box from patches of mine. 1.0 means it always can, 0.5 means it is guessing. The first version was at **0.94**, the best one that jumped at **0.65**, the first one that never jumps at **0.77**, and this one is back at **@@CRITIC@@**. So never jumping no longer costs anything here.
- **A blind judge**, a fresh model each time, saw his box and mine shuffled, unlabelled, redrawn with the same pen. In nine rounds it was never fooled. In the last one my best view got 7/10 for beauty and 9/10 for reading as a 3D box, his got 8 and 8. It has not seen the current version.

What still gives it away: his strokes run right into the tips of the corners, his crossings are covered with strokes where mine show a smooth line, and his hand is less regular.

`critic/` holds the critic, the check for jumps and the [sources](critic/SOURCES.md).

```sh
cargo run --release -- svg box.svg 322,-26
cargo run --release -- film turn.mp4 turn 16.6667 60 1080
cargo run --release -- check 0 100000
cargo run --release -- fit 0 10000
COUNT=90000 cargo test --release -- --nocapture
web/build.sh && python3 -m http.server -d web
```

Needs Rust, an x86-64 processor with AVX2, and ffmpeg with `libopenh264` for films. No other dependencies. The JavaScript version, with the first reproduction of one drawing, is at the tag [`javascript`](https://github.com/chelokot/one-line-box/tree/javascript).

## How it was done

In one long conversation with [Claude Code](https://claude.com/claude-code) that began on 25 December 2026. **[Here is all of it](CONVERSATION.md)**, with my exact prompts, what Claude answered and pictures of every stage.
