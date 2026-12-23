# The clicking order in Flow

Seen working on **2026-12-22**. Button names, menus, limits and prices change; find things by their label or by a screenshot, not by remembered positions. If the screen differs from this page, stop and look before clicking.

An agent with a browser can do steps 2 to 8. **It stops for the user** at sign-in, terms or consent, and before pressing send or any download that costs credits.

## Before you start

- Google's help pages, read 2026-12-23: Omni Flash 1.2 makes 3 to 10 second videos without a subscription and up to 15 seconds on paid plans, at 3 credits a second at 720p up to 10 seconds (1 at 360p). There are 50 free credits a day. Users must be 18 or older. Current figures: [models and features](https://support.google.com/flow/answer/16352836), [credits](https://support.google.com/flow/answer/16526234).
- Both pictures are ready and checked ([pictures.md](pictures.md)), and the prompt is written ([prompt.md](prompt.md)).

## Steps

1. Open `https://flow.google.com/`. Check which account is shown at the top right. **If a sign-in page or terms appear, hand over to the user.**
2. Make a new project, or open the one the user names.
3. Click the prompt box, type `/animate` and press Return. **Start** and **End** slots appear above the box.
4. An agent cannot work a system file window. Before uploading, run this once in the page (again after a reload). It only makes Flow's own hidden file input visible so the agent can attach the user's pictures.

   ```js
   const o=HTMLInputElement.prototype.click;if(!window.__p){window.__p=1;HTMLInputElement.prototype.click=function(){if(this.type==='file'){this.setAttribute('aria-label','flow file input');this.style.cssText='position:fixed;left:10px;top:10px;z-index:999999;display:block;opacity:1;width:200px;height:30px';if(!this.isConnected)document.body.appendChild(this);return}return o.call(this)}}'ok'
   ```

5. Click the **Start** slot, then **Upload media**. Find the element labelled `flow file input` and attach both pictures. Wait 6 to 8 seconds. A person can simply use the file window.
6. Pick the start picture in the list and press **Add to prompt**. Click the **End** slot, pick the end picture, **Add to prompt**. The list reorders, so look at the large preview before adding. If they went in reversed, use the swap button between the two slots.
7. Open the settings at the right of the prompt box: model **Omni 1.2 Flash**, **16:9**, **720p**, the length (10 s), and the number of results (2). Press Escape. At 12 s the screen said an end frame could not be used.
8. Paste the prompt. Zoom both slot thumbnails to confirm the order. **Read the credit number next to the send button and tell the user. Send only after their yes.** About a minute.
9. The download button on the group's title row gave a zip with every result at 720p. Choose from those first ([choosing.md](choosing.md)).
10. For 4K see [4k.md](4k.md).
11. Copy the downloaded files into the user's work folder right away. If the browser blocks a download, the user clicks its allow button.

## When it is stuck

- No upload box: switch the prompt mode off and start again from `/animate`.
- Blocked as a famous person: make a new, invented person and new pictures.
- Any other block: tell the user what the screen says. Do not reword to get around it.

Credits seen on 2026-12-22: four videos of 4 s cost 48, of 8 s 96, of 12 s 168.
