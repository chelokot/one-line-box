# One line box

A program that draws a rectangular box as **one closed line that never crosses itself**, from any angle, and then turns it.

![The box turning, every frame is a single line](images/turn.gif)

The idea and the style belong to [Tyler Foust](https://x.com/TylerFoust13), who draws these by hand ([site](https://www.tylerfoust.com/), [shop](https://www.etsy.com/shop/TFoust10)). This is a study of how his line works. None of his images are in this repository.

![One drawing up close](images/hero.png)

**[Turn it yourself](https://chelokot.github.io/one-line-box/)** in the browser, on a phone too. Full quality films are in the [releases](https://github.com/chelokot/one-line-box/releases).

## It is always one line, and that is proven

**No input whatsoever can make the program draw two lines, or a line that touches itself.** Nothing checks this while it runs. The part that turns ink into a line is written in [Rattle](https://github.com/anthropics/rattle), a language that proves things about the machine code it produces, and the picture is drawn by that very machine code (`src/draw.bin`, 3,667 bytes).

The idea fits in one sentence: the ink grows from a single cell, and a new cell may join only if exactly one way leads into it, so the ink never closes a ring and never falls apart, and its border is one loop.

What the proof says about `draw` in [`kernel/src/main.rt`](kernel/src/main.rt), in terms defined in [`kernel/specs/Lib.antt`](kernel/specs/Lib.antt):

1. **It always finishes**, without overflow or a read out of bounds, for any list of cells and any levels.
2. **The line is the whole border of the ink**, every edge once, back to where it began.
3. **It never touches itself.** If two places on the line are the same point of the page, they are the same place of the line. This is about the final smoothed points, for every point on every piece between them.
4. **Any two drawings are connected by a film without a cut.** Between any two pictures this program can draw, so between any two angles, there is a way to change one into the other cell by cell where every single stop is again one line.

The proof is about a line without thickness. A pen has one, so two strands that do not touch on paper-thin terms can still smear into one. That is a separate rule, in `gaps.rs`: ink and paper are both at least four cells thick everywhere, and a joint that would be thinner is widened to that. The line is 1.56 units thick. **On 4,800 random angles the closest two strands ever came was 2.03 units from centre to centre, and on nine angles out of ten it was 2.8 or more**, so there is always white between them. This is measured and tested, not proven.

![Two strands smearing into one, and the same place with true gaps](images/13-true-gaps.png)

What is not proven:

- That strands keep their distance, see above.
- That the picture looks like a box. The layout in Rust only suggests which cells to ink. If it were wrong, the result would be an ugly line, but still one line.
- That neighbouring angles give nearly the same picture. This is measured, see below.
- The few lines of Rust that hand memory to the proven code. These are tested, with random garbage and with 200 views.
- The machine code in the web page. A browser cannot run `src/draw.bin`, so the page compiles the proven source with the ordinary Rust compiler. A test compares the two on the same inputs, and they draw the same points.

Eight mistakes were planted in the kernel on purpose, and the proof refused all eight. It was checked by running Rattle's own steps by hand and not through Bazel, so [`kernel/BUILD.bazel`](kernel/BUILD.bazel) is there for convenience and has not been run. After a build, `python kernel/extract.py PROGRAM src/draw.bin` cuts the machine code out of the executable.

## It is about 50 times faster

| | JavaScript | Rust |
|---|---|---|
| One 1080p frame, one core | 490 ms | 10 ms |

It was 70 times before the rule about true gaps. A film of 1000 frames takes about 15 seconds with encoding on a busy laptop.

## Can the drawing be a continuous function of the rotation?

**Yes, if the line may cross a beam anywhere. Almost, if it may only do so where Foust does.** The first version, tagged [`continuous`](https://github.com/chelokot/one-line-box/tree/continuous), is continuous and has plain corners. The current one draws after Foust and has single instants where the line changes its route.

![The first, plain version](images/continuous.gif)

The plain version was checked on 2160 half-degree steps along six full circles around the box. Wherever the line moved by more than 6 units, the step was halved again and again to see whether a jump remains. The largest was 1.06 units on a box about 500 units wide, with the line sampled on a grid of 1 unit. This is a measurement and not a formal proof. One of the 2160 frames also had a stray second loop.

What makes it hard, and how it is solved:

1. **One line means the ink is a tree.** The line is the border of a region of ink, and every white face must open to the outside through exactly one passage. Close it and a second line appears. Add another and the box falls in two.
2. **When the box turns, the passage has to move to another beam.** Closing one and opening another is a jump, so the passage slides along the beams instead.
3. **Faces and strokes appear and disappear.** A face seen edge-on folds flat first. A new stroke is born with zero length and grows.

The price is speed. The line does not jump, but it sometimes has to hurry: in the fastest 1% of half-degree steps some point of the plain version travels 180 units or more.

### Why Foust's trick makes it harder

Foust never cuts a passage through a beam. He joins faces only where a hidden beam runs behind a near one: the crossing is busy anyway, so nobody notices that the line slips through. The earlier versions here cheated and let the passage slide along the open beam, where his drawing has nothing.

With honest joints a face can only be attached at a crossing. When the box turns far enough, it has to change from one crossing to another, and there is nothing to slide along in between. This is an argument and not a formal proof. The program picks that moment so that both gaps are just touching, which makes the picture almost the same before and after, although the line runs through it in a different order. The strokes on an edge also swap at one instant when a side turns edge-on.

| 48 steps of 0.3° around the turn | JavaScript | first Rust version | before true gaps | now |
|---|---|---|---|---|
| One line | checked on 1500 angles | proven | proven | proven |
| Strands never smear together | no | no | no | measured on 4,800 angles |
| Steps with a jump above 2 units | 26 | 45 | 34 | 48 |
| Steps with a jump above 5 units | 11 | 41 | 11 | 48 |
| Steps with a jump above 10 units | 2 | 9 | 4 | 28 |
| Largest jump | 20.9 units | 22.3 units | 21.2 units | 30.4 units |
| Trained critic, lower is better | 0.67 | 0.67 | 0.68 | not measured yet |

True gaps have a price: a stroke can no longer begin as a hairline and widen, so it appears with its full width and only grows in length, and at a crossing it sometimes has to be there or not. This is the weakest point of the current version.

A jump is what is left when the step is halved twelve times and the line still moves. The box is about 500 units wide. An earlier version of this page claimed 4 jumps in 420 steps. That check was too loose, and [`critic/jumps.py`](critic/jumps.py) replaces it.

In 24 steps of the version before that, looked at one by one, what was left above 3 units was the line changing its route at a crossing, or strokes swapping when a side turns edge-on. The smaller ones were the grid: the end of a thin gap moves by a whole cell.

## Is it as good as Foust?

**No, but it got much closer.** Two critics were built to answer this without mercy.

- **A trained critic** learned his hand from 25 of his other works and then had to tell small patches of his box from patches of mine. 1.0 means it always can, 0.5 means it is guessing. It went from **0.94 to 0.68**, the last number on angles never used for tuning.
- **A blind judge**, a fresh model each time, saw his box and mine shuffled, unlabelled, redrawn with the same pen. In nine rounds it was never fooled: his gets about 90% "drawn by a human", mine 4 to 7% in the last one. In that round my best view got 7/10 for beauty and 9/10 for reading as a 3D box, his got 8 and 8. The judge has not seen the current version yet.

What still gives it away, in the judge's words: visible passages that only join loops, hidden beams ending in the same rounded cap, and corners that all follow one rule where Foust invents each one.

![Twelve angles](images/twelve-angles.png)

## How it works

1. **Lay out.** `frame.rs` projects the box. `bends.rs` leans the strokes: each is two short halves that run along the box's other two directions, away from the corner nearest to the eye. At a corner the nearer beam wins, its last stroke is the outline there, and the other one gives way. `ribbons.rs` and `links.rs` lay the beams and decide which gaps are open at the crossings. `strokes.rs` draws the strokes, and shakes bare edges a little, as a hand does.
2. **Suggest.** `field.rs` turns this into areas of ink and paper, `pockets.rs` lets cut-off patches grow and shrink instead of popping, `gaps.rs` leaves nothing too thin for the pen, and `order.rs` lists the ink cells as they spread from the deepest one.
3. **Draw.** The proven kernel, `src/draw.bin`, takes that list and returns the line. Its source and proof are in `kernel/`.
4. **Paint.** `paint.rs`, `film.rs`.

`critic/` holds the critic, the check for jumps (`jumps.py`) and the [sources](critic/SOURCES.md).

```sh
cargo run --release -- svg box.svg 322,-26
cargo run --release -- film turn.mp4 turn 16.6667 60 1080
cargo test --release
web/build.sh && python3 -m http.server -d web
```

Needs Rust, an x86-64 processor with AVX2, and ffmpeg with `libopenh264` for films. No other dependencies. The JavaScript version, with the first reproduction of one drawing, is at the tag [`javascript`](https://github.com/chelokot/one-line-box/tree/javascript).

## How it was done

One afternoon, evening and night of [Claude Code](https://claude.com/claude-code) (Claude Opus 5.6) and twenty-two messages from me. My standing instructions for agents are [here](https://github.com/chelokot/machine/blob/main/home/agents/AGENTS.md). The prompts below are exact.

### 15:52

> *(with a screenshot of Foust's post)*  
>
> Hey I saw this and some people in the comments successfully created similar shapes when using LLM to generate code, etc. You can find comments and quotes for this post with different examples (triangles, stars, even Einstein face). You can clearly do it if you put some effort and time and check the criteria and rough edges carefully. But I was thinking about upping the game. What about: ANIMATION  
>
> Let's see how far you can get this.  
> The plan minimum is as follows: you create a program that outputs nice single line output for every angle and position of this rectangular parallelepiped. And then you make an animation out of those. Then each individual frame will be a nice single-line drawing resulting in animation.  
> But ideally, I want to go much further than that. I want nearby frames at least be close for each other for this to not look "boiling". It should not look boiling, find some metrics by which you can evaluate how nice animation looks in dynamic and gauntlet loop against 10-20 top tier hand drawn animations if needed, until your doesn't suck.  
> But what I really want as the most ideal output is for you to find function from block position to single line drawing that is CONTINUOUS. That would be magical, if a single line drawing CONTINUOUSLY transforms representing some interesting 3d rotation of the block, that's the best goal.  
> If that is impossible in a strong form that I want please prove it in some way, present it to me in a way that will be clear to me and explain to me few key points that make it impossible, and try to loose those requirements a bit to see what is the most interesting result that we CAN achieve  
> You can work for hours if needed, only stop when you produced something that will impress me (and hopefully the maestro of single line himself too)  

*Claude works for 36 minutes.*

![First prototype](images/0-prototype.png)

### 16:28

> I see your intermediate results and those look fucking ugly. Please let's start, if possible, with making algorithm reproducing the result in the post that I've sent very closely. So we get similar roundness, density, types of intersections etc first, and then we develop our modifications from there  

*Claude works for 36 minutes.*

![Reproduction](images/1-replica.png)
![First other angles](images/2-first-angles.png)

### 17:04

> This intermediate reproduction is WAY better than what you had before. One thing that I think is still way worse is corner. Your feels like it loses volume near the corners, and it stops wobbling too. Tfoust's corners are nicer. Not all of your are bad, some I like, but generally I think that's the weakest part rn. Also I saw intermediate renders from different angles, those are absolute garbage, do not read as this 3d shape at all and aren't so nicely consistent. Must be much better. Also make a public github repo chelokot/{name} and commit and push all your interemediate results code etc there meaningfully  

### 17:06

> Also in the readme let's have a section something like "how it was done" and there you show my initial prompt, then you working for N minutes, some images of your results, then my response, etc. Basically condensed version of this chat with my exact prompts so that people understand what kind of a flow produced this. You may link my agents md from another repo as well  

*Claude works for 24 minutes. The continuous version is from this stretch.*

![Continuous version](images/continuous.png)

### 17:30

![Some of the frames I complained about](images/feedback.png)

> these three are alright but this corner `[image]` sucks in each  
> `[image]` here it gets even worse  
> `[image]` this is mental illness  
> `[image]` these are fine  
> `[image]` here it looks like few of edges disappeared?? are they "behind"?  
> `[image]` at this point msot of it dissapared lol  
> `[image]` this one is fine, again with a corner I dont like  
> `[image]` these are fine  
> `[image]` this one doesnt have half the edges again  
> `[image]` this one is weird and broken? its not the correct shape  
> `[image]` here no bottom  
> `[image]` fine, no front, no left  
>
> I know this is probably a rough first attempts and you are imporving them yourself, but to speed up the process and give a bit of my view and taste, here is some feedback. Build some better evaluation system that detects when shape is visisbly wrong or weird similar to bad things that I notice here  

*Claude works for 14 minutes: all twelve edges stay visible, and a check looks for missing ones.*

![All edges back](images/3-before-feedback.png)

### 17:44

> dude corners look weird. what is this empty shallow three lines thing. it looks so out of place. The magic of this should be that it's not clear where exactly line takes a turn and goes into another part. In your EVERY such place looks painfully obvious  

*Claude works for 16 minutes.*

### 18:00

> I am tired of explaining why yours are bad. Find a big collection of ones created by Tfoust and first build a critic that will be able to blindly recognise that yours are way worse than his, and then gauntlet loop until yours are as good, from different angles  

*Claude works for 2 hours 20 minutes. It collects about 40 of his drawings, trains the critic, and lets it point at the worst patches:*

![Patches the critic was most sure about](images/critic-accuses.png)

*Beams framed as a pinwheel, so corners fan:*

![Pinwheel](images/4-pinwheel.png)

*Zooming in on his corners shows the rule: the nearer beam wins and marches its chevrons to the tip:*

![Chevron corners](images/5-chevron-corners.png)

*Near beams wide, far beams thin:*

![Depth](images/6-depth.png)

*Passages hidden as one more gap between two strokes:*

![Hidden passages](images/7-passages.png)

*His near strokes turn out to be as fine as the far ones, and his hand wanders more. The biggest late gain, 0.76 to 0.68:*

![Finer strokes](images/8-finer.png)

### 20:20

> why did you send two videos? explain difference shortly  

### 20:23

> Is there anything fundamental preventing us from having both? I'll give you feedback on things that are bad in "as good as Foust's" version later, first I'd like to see the unified version, sounds good to you? Result is pretty cool already. I guess what I imagined is possible. Lot of still frames are not bad, and animation seems pretty continuous, I'm quite invested in this now. But still a bit rough sometimes, trembling weirdly etc. But we'll get there  

*Claude works for almost two hours. One version with both, and narrow faces no longer lose their tips:*

![Unified](images/9-unified.png)

### 22:50

> It's not strictly continuous yet? As in, it can't be, for example, be turned into continous svg paramterized by angles?  

### 23:04

> Apart from that, geometry is kinda fucked, no?  
> In the reference, all conntection are honest ones  
>
> ![Feedback on the joints](images/feedback-joints.png)
>
> here, you have two red ones, that are conencting sides in places, where real image would be completely empty. Reference is more smart. It uses a trick. It overuses the conenction areas for its goals in a clever way. and you are just cheating?  
> also some sides feel to be missing. I might be wrong, but blue ones are missing?  
> Also I dislike the right yellow place, it's almost a bad line  
> and left yellow corner feels like... like it's not built enough to the very corner  
> but all green corners - I like them! good!  
>
> some things are weird  
> for example, sides are generally pretty consistent  
> but they have one "weak spot", like a more empty spot that moves along the side as it rotates. sometimes slow and sometimes it suddenly gets fast  
> `[image 1]` thats weird  
>
> soemtimes things get unreasoanly messy `[image 2]`  
> and this corner facing us is still very often not nice `[image 3]`  
> `[image 4]`  
>
> it need to become better AND continuous  
> also I want animation in video to be a bit faster, maybe 20% faster  

![The four crops, in order](images/feedback-motion.png)

*Claude works for a bit over two hours. No more invented passages: beams join only where they cross, and strokes travel together with the crossing:*

![Honest joints](images/10-honest-joints.png)

### 01:12

> why is all of it so slow. what language is it written in?  

*Plain JavaScript. The drawing itself takes 0.02 s, the check that keeps it one line 0.25 s, the painting most of the rest of 0.42 s per frame.*

### 01:16

> are you fucking crazy. write it in rust to be at least 50x faster with lean proof that it always outputs single line without checing in runtime  

### 01:17

> or, if it's simpler for this goal, you can use rattle or blood. blood is a bit more production ready, but rattle is very good for proving things about executable at the bytes level. check it out, I've used it for my db in another session, it's very good. you can use that, I recommend it  

### 01:21

> and you can prove then also something about output line being continuous when depending on continous change of angle. probably not straightfowrad as technically we are working with finite precision numbers, but perphas you will come up with very strong clever result here  

*Claude rewrites the program in Rust and the part that makes it one line in Rattle, with the proof. On the way it reports that straight edges are now really straight:*

### 01:45

> wait you are moving in the wrong direction ahahaha I was about to say that I want more wobbling for such straight segments, like in the reference  

![Bare edges before and after](images/11-hand-wobble.png)

### 02:04

> btw is blood better here than rust? (for the same reasons why we use blood+rattle instead of rust+rattle for the db)? should be faster to iterate?  

*Claude stays with Rust. A stricter check for jumps then finds two causes nobody had noticed, small white pockets that popped in and out and strokes born at full width. Both are fixed.*

### 02:41

> can this quickly be embodied into the webpage or a small native app where I can have sliders and rotate it realtime  

*Claude builds [the page](https://chelokot.github.io/one-line-box/).*

### 02:51

> Oh my god. This is actually so cool. Coolest shit ever. I can't wait to finish it and show to Tfoust  

### 02:55

> Okay some feedback. I think I should get a bit more into the loop, especially since we can iterate way faster now, and try to get an improvements for some specific things `[image 1]` let's start from this state and focus on this area `[image 2]` then I rotate into this direction. so far good. it looks nice. it's IN THE FRONT. so it's not expected to visually change much! because nothing is in front of it. let's keep rotating `[image 3]` huh! it looks VERY different in the place where there is another edge BEHIND it! doesn't make sense, no? that intersection should be so radical. like it should get into that behind edge very cleverly and sneakily like you know? not very visible like it's almost the same, but you look closer and line actually gets away at one side and returns from another before being the same  
>
> you see that? any ideas how to improve algorithm here?  

![The three screenshots](images/feedback-crossing.png)

*Claude zooms into Foust's crossings. His front rows never lose their rhythm. At four places the line leaves along the edge behind, and in the next stroke another one comes back. Top row before, bottom row after this and the next two messages:*

![Crossings before and after](images/12-crossings.png)

### 03:02

> now that I think about it, our is VERY different from Tfoust reference even for the same angle no? cant we just iterate until its super mega close to the way he's doing it for that angle (but keeping it general and proven well)? we can iterate VERY fast now no? you can have some kind of loss and just hill climb the hell out of it  

*Claude finds the camera of his drawing, compares which way the lines run and how densely at every place of the page, and lets an evolution strategy turn some fifty style numbers. The numbers alone stall. What helps each time is a rule read off his drawing: one direction for all strokes, a winning row whose last stroke is the outline, a back edge that keeps its own strokes behind the front one. The distance to his drawing falls from 0.98 to 0.45, where his own drawing shifted by three units scores 0.07 and an empty page 3.0.*

### 03:22

> I really dislike places where it's like "ehhh technically not crossing because there is like 0.0000001mm gap if you look closer" but the look touching OR WORSE where the line actually DOES touch because it has THICKNESS and proof is probably only for line without thickness??? like the first one. clearly the line overlays itself here??? and makes it look VERY weird, very non-single-line-ish, no? can we make that a bit stricter? to have true gaps?  

*Correct, the proof was about a line without thickness. Claude makes both colours at least four cells thick, see the top of this page.*
