# The pictures: start frame, end frame, look reference

Flow animates from the pictures you give it. They decide the camera, the people, the light and the size of the action more than the prompt does.

Use Gemini image generation: in the Gemini app, through the API, or through a command line agent you already have. Another image tool is fine if it can **edit a picture you give it**; the end frame depends on that. None is required by the scripts.

Use invented people only. Do not upload a photo of a real person.

## Ask for the start frame

Say, in this order: the shape (16:9), where the camera stands and how high, what fills the frame, who or what is in it and their pose at the first moment, the light, and what must not be there.

Example (**not run**):

```text
A 16:9 photograph. Camera on a tripod at chest height, about 1.5 m from a wooden kitchen table, looking slightly down. A ceramic teapot and one empty cup sit on the table. A person in a plain dark green sweater, seen from the shoulders to the table, holds the teapot just before pouring. Soft window light from the left, a plain warm wall behind. No text, no logos, no labels, no other people.
```

About camera height: the picture often comes out higher than you asked. Ask for a low tripod height and judge the result, for example by how much the near and far parts of the floor overlap.

To keep a look across shots, attach an approved picture and say "same place, light and colours as this picture".

## Make the end frame from the start frame

Attach the start frame and ask for a change. Do not describe the whole scene again; that invites a new scene.

Example (**not run**):

```text
Edit this picture: a few seconds later. Keep the camera, framing, table, wall, light, the person's face and clothes exactly as they are. Change only this: the teapot is now tilted and nearly empty above the full cup, steam rises from the cup, and the person's free hand has moved to the saucer.
```

**The end picture sets how big the action is.** If the two pictures differ by a small gesture, the video will be a small gesture, however strongly the prompt asks. For a big movement, make the start the fullest wind-up and the end the fullest follow-through.

## Check both before spending Flow credits

Put them side by side at full size.

- Same camera: table edges, horizon and walls line up.
- Same person, clothes and light direction.
- The thing that should move has moved far enough; nothing else has.
- Hands have the right number of fingers; nothing floats or merges.
- No lettering or logos anywhere. Fix them now; it is cheaper than in video.
- Everything the action needs is inside the frame at both ends, including the other person in a two person action.

Make two candidates of each and choose.
