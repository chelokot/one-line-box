# One line box

A program that draws a rectangular box as **one closed line that never crosses itself**, from any angle, and then turns it. **The line never jumps**: it is a continuous function of the angle.

![The box turning, every frame is a single line](images/turn.gif)

The idea and the style belong to [Tyler Foust](https://x.com/TylerFoust13), who draws these by hand ([site](https://www.tylerfoust.com/), [shop](https://www.etsy.com/shop/TFoust10)). This is a study of how his line works. None of his images are in this repository.

![One drawing up close](images/hero.png)

**[Turn it yourself](https://chelokot.github.io/one-line-box/)** in the browser, on a phone too. Full quality films are in the [releases](https://github.com/chelokot/one-line-box/releases).

## Why it never jumps

There is no grid, no search and nothing that is remembered from the frame before. The line is one formula of the angle, about 2,000 lines of it, and it is built so that a jump has nowhere to hide:

1. **Numbers that depend on the angle have a type of their own**, `Real` in [`core/src/real.rs`](core/src/real.rs). The compiler lets you add, multiply, take the smaller one or fade from one to another. All of that is continuous. It does not let you write `if a < b`.
2. **There is one exception, and only one: is this face of the box turned to the eye?** There used to be fourteen kinds of decisions: which edge a channel opens through, on which side of the outline a place lies, which of two openings comes first, and so on. I did not prove them one by one, I got rid of them. Every channel now opens at its own end of its own edge, for example, so nobody has to choose.
3. **At that one decision both sides draw the same line.** A face that turns away looks like a line, with all four corners on it, and it has no channels long before that.
4. **What has shrunk to nothing is left out.** A stroke of zero length is not drawn, a channel of zero width is not walked into. And where the nearest of several edges is picked, all that is done for it fades to nothing while the next one comes up to it. That is the last place where a jump could come from: something that is left out too early. [`core/src/forks.rs`](core/src/forks.rs) says for each kind why it is not.
5. **A test goes looking for all of these places** and does not believe the words. It turns the box from random angles until the program takes another way, closes in on that place until the two views are less than 0.0000000000001 radians apart, and walks along both lines at the same speed. From there it looks for a place of another kind and goes back and forth between the two with smaller and smaller turns, because the rarest jumps are where two of them meet. **In @@HITS@@ hits the two lines were never more than @@JUMP@@ units apart**, on a box about 500 units wide.
6. **Round corners cannot add a jump.** Every point of the final line is the average of the sharp line a bit before and after it, and averages of near things are near.

Points 1, 2 and 6 are proofs, the first two checked by the compiler. Points 3 and 4 are arguments, and point 5 is a very hard test of them, not a formal proof. The test earned its place: it found more than a dozen real jumps, and all of them are gone. The worst of the late ones was a stroke that jumped by 14 units when a channel was born next to another one that was only half there. An earlier version with all fourteen decisions had passed 99,713 hits without a jump, and still this one was waiting. That is why I would rather have no decisions than tested ones. The very last one was in the rule that keeps strokes apart: a newborn channel cut a side in two, and the rule measured from the ends of sides.

**Not jumping is not the same as being slow.** When a channel opens, the strokes around it make room within a small part of a degree. A second test hunts for the fastest place it can find. In half of 20,000 short turns nothing moved faster than @@S2@@ units per degree, in nine out of ten nothing faster than @@S10@@. The fastest place of all moved at @@SMAX@@, which on film looks like a stroke that was not there a frame ago.

Before and after, with a checker that knows nothing about walls ([`critic/jumps.py`](critic/jumps.py)). It turns the box by 0.3 degrees and halves the step up to twelve times wherever something still moves by more than 2 units:

| Steps that still move after twelve halvings | the version with the grid | now |
|---|---|---|
| by more than 2 units | 48 of 48 | @@J2@@ of 800 |
| by more than 5 units | | @@J5@@ of 800 |
| by more than 10 units | 31 of 48 | @@J10@@ of 800 |
| the most | 30.5 units | @@JMAX@@ units |

@@JTEXT@@

## Is it really one line?

**One closed line: always.** The program never collects pieces. It walks once around the box, turns into every channel and comes out again, and writes down the way.

**It never touches itself: half by construction, all of it measured, not proven yet.** The strokes, nearly all of the line, keep apart by a rule in [`core/src/apart.rs`](core/src/apart.rs): when two strokes of different rows come closer than 2.3 units, both get shorter, and at 1.8 units the parts that are too close are gone. A shorter stroke is a part of the longer one, so nothing else can get closer by that. This is not a check at the end that throws a bad line away, the rule fades in like everything else. What has no such rule yet is the bare way around the box and through the channels. In @@VIEWS@@ random views the line crossed itself zero times, and the narrowest gap was @@GAP@@ units from middle to middle. In 99.9% of them it was at least @@GAP999@@. The pen is 1.56 units wide, so there was white between any two strands every single time. The box is about 500 units wide.

An earlier version had it the other way around. It grew ink cell by cell and [a proof in Rattle](https://github.com/chelokot/one-line-box/tree/rattle/kernel) guaranteed that the border was one line that never touches itself, but it jumped all the time and was six times slower. That version is at the tag [`rattle`](https://github.com/chelokot/one-line-box/tree/rattle).

## Does it draw the right thing?

Behind the drawing there is a solid figure: a box made of square bars, with a gap along every edge where both faces are turned the same way. How thick the bars are and how wide the gaps is fitted to one of his drawings, which matches the figure at 86%.

To compare a line with a solid figure, fill the short gaps: every white point becomes black that lies on a straight piece, shorter than some length L, between two black points. Then divide the black that both pictures share by the black that at least one of them has.

**For every rotation that I looked at there is an L with which the fit is above 75%.** @@FITS@@

![The line, the same line with its short gaps filled, the figure, and the difference](images/figure.png)

The part of the program that judges this, [`box/judge.blood`](box/judge.blood), builds the figure and fills the gaps by itself, without the code that draws. The measurement is not a proof: between the angles that I looked at there are others.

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

## Rattle inside, Blood around it

The formula and everything around it are two programs in two languages:

- **[`core/`](core) is the formula**, in [Rattle](https://github.com/anthropics/rattle): Rust with a compiler that only hands out a program together with a proof. It reads fourteen numbers, the rotation, the zoom, the width of the sides and the three lengths of the box, and answers with the points of the line. What Rattle proves today is that **nothing undefined can ever happen in the machine code**, for any input. It does not prove yet that the line never crosses itself or never jumps. That is what comes next, and it is why the formula lives there.
- **[`box/`](box), [`app/`](app) and [`web/`](web) are the rest**, in Blood: films, pictures, the judge, the checks and the page.

The proved program, the same code from an ordinary Rust compiler, and the one in the page give the same bits: @@SAME@@.

| `core/src/` | |
|---|---|
| `real.rs` | numbers that cannot jump |
| `frame.rs` | the box as the eye sees it, and where edges cross |
| `channel.rs` | the channels, where each opens and where it ends |
| `row.rs` | how the strokes of a row stand and lean |
| `outline.rs` | the walk around it all |
| `apart.rs` | strokes that come too close to each other both give way |
| `round.rs` | round corners |
| `hand.rs` | how every stroke differs from the next one, and how thick the line is at each place |
| `style.rs` | every number of the style |
| `forks.rs`, `measure.rs` | the test that looks for jumps |

| `box/` | |
|---|---|
| `order.blood` | does the line cross itself, and how narrow are the gaps |
| `figure.blood`, `judge.blood` | the figure, and how well the line covers it |
| `view.blood`, `line.blood`, `paint.blood` | rotations, lines and pictures |

## Speed

| 1080p frame, one core | |
|---|---|
| JavaScript | 490 ms |
| Rust with the proven grid | 10 ms |
| now, with the proof | @@MS@@ ms |

## Is it as good as Foust?

**No.** 

- **A trained critic** learned his hand from 25 of his other works and has to tell small patches of his box from patches of mine. 1.0 means it always can, 0.5 means it is guessing. The first version was at **0.94**, the best one that jumped at **0.65**, the first one that never jumps at **0.77**, and this one is back at **0.65**. So never jumping no longer costs anything here.
- **A blind judge**, a fresh model each time, saw his box and mine shuffled, unlabelled, redrawn with the same pen. In nine rounds it was never fooled. In the last one my best view got 7/10 for beauty and 9/10 for reading as a 3D box, his got 8 and 8. It has not seen the current version.

What still gives it away: his strokes run right into the tips of the corners, his crossings are covered with strokes where mine show a smooth line, and his hand is less regular.

`critic/` holds the critic, the check for jumps and the [sources](critic/SOURCES.md).

```sh
./build.sh                                              # everything, with the formula from an ordinary Rust compiler
RATTLE=... RATTLE_ROOT=... RATTLE_LIBRARY=... core/prove.sh   # the formula again, with the proof
build/one-line-box svg box.svg 322,-26
build/one-line-box film turn.mp4 turn 16.6667 60 1080
build/one-line-box check 0 100000                       # crossings and gaps in random views
build/one-line-box fit 0 10000                          # the fit with the figure
(cd core && COUNT=90000 cargo test --release -- --nocapture)   # jumps
web/build.sh && python3 -m http.server -d build/web
```

Needs Blood 0.0.23, Rust, an x86-64 processor with AVX2, and ffmpeg with `libopenh264` for films. `core/prove.sh` explains what it wants from Rattle. The version all in Rust is in the history before the move, and the JavaScript version, with the first reproduction of one drawing, is at the tag [`javascript`](https://github.com/chelokot/one-line-box/tree/javascript).

## How it was done

In one long conversation with [Claude Code](https://claude.com/claude-code) that began on 25 December 2026. **[Here is all of it](CONVERSATION.md)**, with my exact prompts, what Claude answered and pictures of every stage.
