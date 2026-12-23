# Worked example: a tennis take

One subject, shown in full. It was run on 2026-12-22 with Omni 1.2 Flash, start and end pictures, 16:9, 720p, one 10 second take, two results. The players are invented.

## The pictures

- Camera on a tripod behind one baseline. The prompt for the picture asked for 7 m behind and 1.6 m high; the accepted picture measured about 3.4 m high from the court lines, and a rejected one 5.7 m.
- Plain dark backdrop, the whole near baseline in frame, no crowd, signs or logos.
- A second player added on the far side by editing the first picture. Without an opponent the video was rejected.
- The end picture made from the start picture, changing only positions and poses: near player airborne with the racket wrapped behind the other shoulder.

## The prompt that was accepted

```text
Exact pixel-locked low tripod framing from the starting image. Zero camera movement, zoom, pan, tilt or reframing. One single unbroken 10 second take, no cuts, no slow motion, real-time speed. Two top professionals trade full-power baseline shots with one yellow tennis ball. The near man (navy shirt, seen from behind) hits FOUR huge, violent, full-amplitude forehands, exactly as big as the poses in the start and end images. Every one of his strokes has the same large shape: hips and shoulders coil far away from the net, left arm stretched across the body, the racket goes high and FAR BEHIND his back with a long straight arm, knees bend deep, the racket head drops below the knee, then hips fire first and the whole body uncoils, the racket whips through a giant arc in front of him and wraps completely around his left shoulder, both feet leave the ground. Never a short arm-only push, never a compact swing, never upright straight legs. Timing: second 0.6 he uncoils from the starting pose and smashes the ball on the right side; he sprints left with long explosive steps, second 3.6 full jumping inside-out forehand on the left side; he sprints right, second 6.6 full running forehand on the right side; he sprints left, second 9.6 full jumping forehand that ends in the final image. The far man (white shirt) returns every ball from behind the far baseline with full forehands at seconds 2.1, 5.1 and 8.1. The ball always flies from racket to racket over the net, bounces once, and leaves the strings in the opposite direction. It never passes through a racket or a body. Explosive shoe squeaks, deep heavy racket hits, no music, no voices. Plain clothes without any logo or lettering.
```

The last two sentences about the ball did not work by themselves: the generated ball still vanished, doubled and crossed the racket. It was erased and replaced with a simulated one ([ball tools](../ball-sports/README.md)).

## What went wrong on the way

| Rejected because | Change that fixed it |
|---|---|
| Players drawn in 3D code looked stiff | People from Flow; code only for camera, ball and editing |
| Racket went through the ball | Ball erased and simulated |
| Never a full swing | Swing written second by second |
| Small swings again | Start picture at full wind-up, end picture at a jumping finish |
| Only a start picture | Start and end |
| No opponent | Both players in both pictures |
| Stuttered | One 10 s take, no splicing |
| Camera too high | Tripod height pictures |
| Shots did not match | All from the same court picture |
| Felt slow | Played at 1.25 times, short cuts |
| Followed view shook | 60 fps in-between frames |
| Brand logos appeared on shoes | Painted out frame by frame |
| Doubled racket in an in-between frame | That player taken from the frame before |
| Enlarged ball jittered | Original frames where it is enlarged |
| Ball crossed the far player's chest after one hit | That stretch cut in editing |
