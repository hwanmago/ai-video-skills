# Repairs

Keep the original. Every repair writes a new file.

| Fault | Fix |
|---|---|
| Camera drifted, it was meant to be still | `repair.py take.mp4 fixed.mp4` |
| Frozen frame | the same command |
| Click or pop in the sound | the same command |
| Skipped frame (you looked and saw it) | add `--fill-jumps` |
| A hit or tap is heard early or late | `align_sound.py`, see [sound.md](sound.md) |
| Looks choppy when cropped or followed | `inbetween.py` for twice the frame rate |
| A ball goes through a racket, splits or vanishes on a court | [the ball tools](../ball-sports/README.md) |

`repair.py` checks its own result and exits 1 if anything is left. `--fill-jumps` adds picture only, not sound: that is right when the picture skipped and the sound did not. Listen once.

## Repairs you do by hand

These depend on the picture, so there is no script. The method worked on the tested take:

- **Lettering or a logo the model invented** on clothes or walls: mark its outline on one frame, follow it through the others with optical flow, and fill it from around it (OpenCV `inpaint`). Select by outline, not by colour or brightness, or the whole shoe or shirt turns to mush.
- **A doubled limb or racket in an in-between frame:** replace that person in that frame with the same person from the frame before. With a still camera the join does not show.
- **A ghost where someone stood still for long** after building an empty background from the take: fill that area from another take made from the same pictures.
- **Grain or scratches the 4K step added to a flat surface:** replace that area with the median of many frames.

Never use these to remove a watermark or any mark that says the video was generated.
