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

## Where the line goes

![Twelve angles](images/twelve-angles.png)

Imagine the box cut out of paper. A channel runs along every edge inside of it, so that the faces come apart, and every channel is open to the outside in exactly one place. The border of that paper is one line.

The question is how to get from one side of an edge to the other without a visible seam, and Foust's answer is the best trick in his drawings: **the line slips through where an edge behind passes under an edge in front.** That place is busy anyway. Here the rows of strokes in front run on through the crossing without losing a beat, and two short parallel lines along the edge behind carry the line across.

The rest of the hand is read off his drawing:

- Every stroke bends once. Its first half runs along the edges that go away from the face behind it, its second half along the face.
- At a corner one row wins and runs to the very tip. The other one starts right behind it.
- Strokes in front are longer than strokes behind.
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
| `walls.rs`, `measure.rs` | the tests |
| `paint.rs`, `film.rs`, `web.rs` | pictures, films, the page |

## Speed

| 1080p frame, one core | |
|---|---|
| JavaScript | 490 ms |
| Rust with the proven grid | 10 ms |
| now | 1.7 ms |

## Is it as good as Foust?

**No.** From his camera, by the way the lines run and how dense they are, the current version is 0.78 away from his drawing. The version that jumped was at 0.45, after an evolution strategy had tuned some fifty numbers on exactly that view. For scale, an empty page is at 3.0.

- **A trained critic** learned his hand from 25 of his other works and has to tell small patches of his box from patches of mine. 1.0 means it always can, 0.5 means it is guessing. The first version was at **0.94**, the best one that jumped at **0.65**, and this one is at **0.77**. So never jumping still costs something.
- **A blind judge**, a fresh model each time, saw his box and mine shuffled, unlabelled, redrawn with the same pen. In nine rounds it was never fooled. In the last one my best view got 7/10 for beauty and 9/10 for reading as a 3D box, his got 8 and 8. It has not seen the current version.

What still gives it away: his strokes run right into the tips of the corners, his crossings are covered with strokes where mine show a smooth line, and his hand is less regular.

`critic/` holds the critic, the check for jumps and the [sources](critic/SOURCES.md).

```sh
cargo run --release -- svg box.svg 322,-26
cargo run --release -- film turn.mp4 turn 16.6667 60 1080
cargo run --release -- check 0 100000
COUNT=90000 cargo test --release -- --nocapture
web/build.sh && python3 -m http.server -d web
```

Needs Rust, an x86-64 processor with AVX2, and ffmpeg with `libopenh264` for films. No other dependencies. The JavaScript version, with the first reproduction of one drawing, is at the tag [`javascript`](https://github.com/chelokot/one-line-box/tree/javascript).

## How it was done

One afternoon, evening, night and the next day of [Claude Code](https://claude.com/claude-code) (Claude Opus 5.6) and twenty-six messages from me. My standing instructions for agents are [here](https://github.com/chelokot/machine/blob/main/home/agents/AGENTS.md). The prompts below are exact.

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

*Correct, the proof was about a line without thickness. Claude makes both colours at least four cells thick:*

![Two strands smearing into one, and the same place with true gaps](images/13-true-gaps.png)

### 04:35

> very good progress with achievieng true gaps! looks way cleaner now
> also good progress at crossing, but still not perfect, attaching one of examples
> and yeah I propose you to keep improving corners, jumps and hill climbing even closer to Foust
> and always make sure you are iterating as fast as possible, making full use of our super fast code (make sure to keep it being fast if needed!)

![The two screenshots](images/feedback-crossing-2.png)

### 05:15

*(only a picture: his drawing next to mine, with marks. Green: his edges behind carry straight on through the rows in front. Red: my crossings have smooth lines where his have strokes. Yellow: my corners are hollow. It shows his drawing, so it is not here.)*

### 05:50

> Dude i dont care just be way more smart and come up with improvement and PROOF that it has no jumps EVER

*Claude throws away the grid, the search and the proven kernel, and writes the line as one formula of the angle. Then it hides every angle behind a type that cannot be compared, so that a jump has nowhere to go but fourteen named places.*

### 06:05

> Intermediate results that I see are very weird. I will go to sleep soon. You can be working for hours. Studying all my past feedbacks and understanding the, deeper and applying them to judge your best result more more. Making it better and better and better, proving more properties of it. It needs to get VERY good

*Claude works until the afternoon. A test that hunts for the fourteen places finds a dozen real jumps, one after the other. The last ones are a stroke that was half a unit longer on one side of a wall. When they are all gone, the strokes in front are longer than those behind, as in his drawing.*

*Then it measures how much of the rows is hollow. The corner nearest to the eye is the worst, and strokes on the inner side of a bend now stand right up to it. And it asks the critic about the version without jumps for the first time. The answer is bad: 0.94, as in the beginning. The critic also says why: the strokes stand too far apart, lean too little and bend too early. All three are numbers of the style, so the reasons why nothing jumps stay the same. With new numbers it is 0.77.*

*Denser strokes make a rare flaw visible: in 8 of 500,000 views two strands come closer than the pen is wide. The first fix for that brings back a jump of 0.06 units, and the test finds it within a minute. After the second one the narrowest gap in a million views is wider than the pen.*

*And then the long run of the test finds one more jump, by 6 units, once in 88,626 hits. At that angle two edges behind pass right behind the nearest corner at the same moment, and a stroke makes room for a channel by one rule on one side and by another rule on the other. The two rules were there before, but only the denser strokes make the difference visible. Now it is one rule, and the test learns to look for such meetings on purpose.*

![Twelve angles](images/twelve-angles.png)
