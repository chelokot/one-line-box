# One line box

A program that draws a rectangular box as **one closed line that never crosses itself**, from any angle, and then turns it.

![The box turning, every frame is a single line](images/turn.gif)

The idea and the style belong to [Tyler Foust](https://x.com/TylerFoust13), who draws these by hand ([site](https://www.tylerfoust.com/), [shop](https://www.etsy.com/shop/TFoust10)). This is a study of how his line works. None of his images are in this repository.

![One drawing up close](images/hero.png)

Full quality films are in the [releases](https://github.com/chelokot/one-line-box/releases).

## Can the drawing be a continuous function of the rotation?

**Yes, if the line may cross a beam anywhere. Almost, if it may only do so where Foust does.** The first version, tagged [`continuous`](https://github.com/chelokot/one-line-box/tree/continuous), is continuous and has plain corners. The current one draws after Foust and has a few single instants where the line changes its route.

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

| | plain | after Foust, before | after Foust, now |
|---|---|---|---|
| One line | 2159 of 2160 frames | 1500 of 1500 angles | 1500 of 1500 angles spread over the sphere |
| Steps of 0.3° with a jump above 2 units | 0 | 57 of 200 | 4 of 420 |
| Largest jump found | 1.06 units | 36 units | 13 units |
| Points that tremble | 1.7% | 13.6% | 4.6% |
| Trained critic, lower is better | not measured | 0.68 | 0.65 |

A point trembles when its motion changes by more than 1 unit from one 60 fps frame to the next. The two larger of the jumps that are left happen at the moment a face turns out of view.

## Is it as good as Foust?

**No, but it got much closer.** Two critics were built to answer this without mercy.

- **A trained critic** learned his hand from 25 of his other works and then had to tell small patches of his box from patches of mine. 1.0 means it always can, 0.5 means it is guessing. It went from **0.94 to 0.65**, the last number on angles never used for tuning.
- **A blind judge**, a fresh model each time, saw his box and mine shuffled, unlabelled, redrawn with the same pen. In nine rounds it was never fooled: his gets about 90% "drawn by a human", mine 4 to 7% in the last one. In that round my best view got 7/10 for beauty and 9/10 for reading as a 3D box, his got 8 and 8. The judge has not seen the current version yet.

What still gives it away, in the judge's words: visible passages that only join loops, hidden beams ending in the same rounded cap, and corners that all follow one rule where Foust invents each one.

![Twelve angles](images/twelve-angles.png)

## How it works

- `box.js` draws one rotation out of four steps. `frame.js` projects the box. `bends.js` leans the strokes: at a corner the nearer beam wins and marches its chevrons right to the tip, the other one gives way. `ribbons.js` lays the beams and their crossings, and `links.js` decides which gaps are open there, so that everything hangs together as one tree. `strokes.js` draws the strokes.
- `contour.js` turns them into a field, repairs what is still cut off, and traces the border. A border of one connected region cannot cross itself.
- `film.js`, `sheet.js` draw films and still sheets. `scan.js`, `continuity.js`, `judge.js` look for second lines, jumps and missing edges.
- `critic/` holds the critic and its [sources](critic/SOURCES.md).
- `thread.js`, `original.js`, `replica.js` are the first study, the reproduction of one drawing.

```sh
node sheet.js box.png 1 1600 322,-26
node film.js turn.mp4 turn 16.6667 60 1080
```

Needs Node 24 and ffmpeg with `libopenh264`. No dependencies.

## How it was done

One afternoon and evening of [Claude Code](https://claude.com/claude-code) (Claude Opus 5.6) and twelve messages from me. My standing instructions for agents are [here](https://github.com/chelokot/machine/blob/main/home/agents/AGENTS.md). The prompts below are exact.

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
