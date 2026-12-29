# AI generation (Window › AI Gen)

Fill a selection with an image from a generative model: a **local** model run by
[ComfyUI](https://github.com/comfyanonymous/ComfyUI), or a **cloud** model behind an API key
(OpenAI GPT Image, Google Gemini "Nano Banana", xAI Grok Imagine, Meta Muse Image, Black Forest
Labs FLUX, or several providers' models through one OpenRouter key).

PhotoCraft does not run models itself and bundles none. It builds the request, sends it to the
back end you set up, and places the answer on a new layer.

## Using it

1. **Edit › Preferences › Generative AI…** (a section of its own in the Preferences dialog, under
   Integrations) has three pages:
   - **Manage Models**. At the top, on one line, what is set up: **Cloud models** and **Local
     models**, each with its count and a switch that offers that kind in the AI Gen panel or
     leaves it out (what each kind is: in its tooltip). A provider without a key, or a server
     that could not be read, is said on a line under it.
     **+ Add Model**, on the right, adds a cloud model, a local one by architecture, or one of
     the models made for inpainting. Below, every model in one list beside the selected one's
     settings: cloud models first, then local, each in your order, which is the order of the
     panel's model list. Under each name the list says what the model is used for (*Text to
     image*, *Editing*, *Inpainting*), and the filters above it (**All**, **Text to Image**,
     **Editing**, **Inpainting**, each with its count) narrow it to one of those. The selected
     row has arrows that move it up or down among its kind. Under the list: **Scan Server** adds
     a model for every model file the ComfyUI server has; **Restore Defaults** puts back the
     recommended models that are missing, and changes nothing else; **Recommended Order** sorts
     the list best and newest first. A local model whose file the server doesn't have is marked.
     The list is grouped by where models run from: **Cloud** (their provider, with your API
     key), **Internal** (PhotoCraft's own models folder), **External** (a models folder of yours,
     or your own ComfyUI) and **Not Installed** (files in none of those), each on its own colour.
     Click a group's header to fold it away; folded groups stay folded, across launches.Under a
     model's settings, **Reset to Defaults…** asks, then puts every setting back as PhotoCraft
     sets it up (a recommended model's own defaults, else what Scan Server makes of its file) and
     removes its LoRAs, from its settings and from the AI Gen panel; its name and its switch stay.
     **Remove Not Installed…** (under the list) asks, naming them, then removes the local models
     whose files are in none of the folders the engine reads (left over from another ComfyUI);
     recommended models stay, to be installed.
   - **API Keys**: one key per provider.
   - **Engine**: which ComfyUI runs local models, in a card at the top: the one the setup
     installed (**Internal**, its version and folder, **Repair**, **Remove Local
     AI…**), your own ComfyUI (**External**), or none yet (**Set Up Local AI…**). Under it
     the address, **Connect**, the timeout, and starting ComfyUI automatically (below). For the
     installed engine its Python, folder and arguments are folded under **Launch settings**: the
     setup fills them in.
   - **Model Folders**: every models folder local models are read from, one row each: the
     setup's own (**Internal**) and the ones you added (**External (read only)**). A row shows its path and what it has (diffusion models, LoRAs, text encoders, …);
     click it to list its files. **Refresh** reads it again, the arrow opens it in Explorer /
     Finder, the bin stops reading an added folder after asking (nothing in it is deleted). What
     could run only thanks to that folder leaves the lists: models Scan Server found in it, and
     LoRAs whose files were there (in each model's settings and in the AI Gen panel); a
     recommended model stays, switched off, so the setup can install it. A folder that
     isn't there now (a drive that isn't plugged in) says so. Adding a folder lists the models in
     it at once, from its files, without starting ComfyUI (the engine reads the folder the next
     time a local model needs it). **Add Folder…** and **Download
     Models…** (the setup wizard) are underneath. With your own ComfyUI there is only its
     folder: its own `extra_model_paths.yaml` names any others.
2. **Window › AI Gen** — a tab next to Properties and Adjustments. It has two tabs of its own:
   **Create** makes a new image from a prompt, **Edit** changes a picture that is there (below).
   Pick a model, write a prompt, press **Generate** (or ⌘/Ctrl+Return in the prompt). The prompt
   box fills the height of the panel: drag the edge of the dock group to make it taller. The gear
   opens that model's settings.
3. The result is a new layer over the **selection's bounds** (the whole canvas without a
   selection), named after the model and the prompt (`[flux_2_klein] a deer eating grass`). The selection becomes the layer's mask, so a lasso or feathered selection shapes
   the result and stays editable. One undo step; Esc or Cancel stops a running generation.

4. A generated layer **remembers what it was made with**: the model, the prompt, what was
   done (created, a selection filled, changed by instruction, restyled) and its settings
   (strength, context, the source picture, alpha), and the seed. Select the layer and click
   **Load from layer** (beside the model; just its icon in a narrow panel) to put the prompt it was made with in
   the prompt box, in place of what is there, and choose the model it was made with again
   (Change's model for a fill or a change, the other one for a creation or a restyle), when
   that model is still offered. The tab, the task and the other settings stay as they are.
   The prompt box takes the focus, and Ctrl+Z in it puts back the prompt that was there (the prompt only).
   Selecting a layer by itself loads nothing (except on the Regions tab, below). The button is off for a layer
   that was not generated, and while a generation is running. The settings are saved in `.pcraft` files, in PSD and PSB files and in
   layered TIFFs, and copied with the layer (Duplicate Layer); flat formats (PNG, JPEG…) don't
   keep them. In a PSD they are one item (`pcGn`, JSON) of the layer's `shmd` metadata block,
   next to the items Photoshop keeps there: other programs step over it, so the file opens as
   any PSD does. Whether Photoshop writes the item back when it saves the file again has not
   been checked; if it does not, the settings are gone from that copy.

**Size.** The selection decides the shape. Models are trained near one megapixel and need edges
in multiples of 16, so a model renders at about its **Render size (MP)** in the selection's
aspect ratio, and the result is scaled to cover the selection and cropped to it. Set it to 0 to
render at the selection's own size. The panel shows what will be asked (`Selection 520 × 571 px
→ 976 × 1072 px`). Ming Image is an exception: it renders at two megapixels (see *Ming Image*
under *Local models*). MOSS Image is the other: it renders at the selection's own size (see
*MOSS Image*).

## Create and Edit

The two tabs across the top of the panel say what you are there to do.

**Create** generates a new image from the prompt alone, as above. It lists the models that
generate. Its second tab, **Regions**, lays the scene out in boxes for the models trained on
that (see *Regions*).

**Edit** changes a picture that is there. The row under the tabs chooses the task:

- **Change** changes the picture as the prompt says. With a selection only that part changes, and
  the rest stays exactly as it was; without one the whole picture is changed. It lists the models
  that edit or inpaint, and how the model is asked follows from the model:
  - an **edit model** (Qwen Image 2.1, FIBO 2, MiniMax H3 Image, SenseNova U1.6, Ideogram 4.6, Ming Image, Qwen Image Edit, FLUX.2, the cloud models) is shown the
    picture and told what to change: "make the jacket red leather". See *Changing by
    instruction*.
  - an **inpainting model** (FLUX.1 Fill, Qwen Image with the InstantX ControlNet, or a model
    ticked **Supports inpainting**) is given the selection as its mask and paints what the prompt
    describes inside it: "a deer eating grass". It needs a selection. See *Filling a selection*.
  - a model that does both (FLUX.2; a cloud model ticked **Supports inpainting**) is asked by
    instruction unless **Advanced › Method** says **Fill the selection**.

  The hint in the prompt box says which it is: "Say what to change…" or "Describe what to paint
  in the selection…".
- **Restyle** redraws the picture following the prompt, keeping its composition. See *Restyling*.

Change has its own choice of model, as it lists other models than Create and Restyle, which
share theirs. Until one is chosen, Change uses Qwen Image 2.1, the recommended edit model, when it is
set up, ahead of the cloud models (so does `ai.generate` with `"mode": "imgEdit"` and no `model`).
FLUX.3 Klein is not offered for Change: ComfyUI's template edits with it, but asked
to add a deer to a meadow it drew malformed animals (2026-10-16), so it creates and restyles only.

**The mask tools** under the prompt of a change mark what to change without leaving the panel
(*Filling a selection* describes them). They work for an instruction as well: what is marked
scopes the change.

**Advanced**, above Generate, opens the settings few generations need:

| Setting | For | |
|---|---|---|
| Method | a change, with a model that does both | **By instruction** or **Fill the selection** |
| Quality | a change by instruction | how much of a local model's schedule to run |
| Seed | everything | the number the image starts from. Empty: the model's own setting, a new seed each time unless it has a fixed one. The lock keeps the seed of the last image, so the next one differs only by what you change; click it again for a new seed each time |

Steps, CFG, sampler, scheduler and the other rendering parameters are per model, in its settings
(the gear).

**The Generate row** has, left to right, a restyle's Strength (in a narrow panel on a row of its
own above), **Style**, the **batch** menu and **Generate**. Alpha Channel is the last row of
**Advanced** (for a new picture or an edit):

- **Style** opens the style picker: 24 presets as thumbnails, one subject (a woman in a mustard
  jacket with a red mug, by a plant, before a teal café wall) throughout so the treatments
  compare, under a tab list of their groups: **All | Photography | Illustration | Traditional art
  | 3D & craft | Graphic & experimental**. **No preset** (the default, first in every tab) leaves
  the prompt alone. Hovering a tile shows it larger with a few words about the look; the chosen
  one is framed in the accent with a check, and the button then shows its name. A preset is a
  sentence about the medium and its marks added after the prompt (`Style: a watercolour painting
  with translucent layered washes…`), so the prompt stays about the subject; it works with any
  model, and the layer keeps the preset (Load from layer chooses it again). `ai.styles` lists
  them with their sentences.
- **The batch menu** (1× to 10×) makes that many images from the prompt in one go, each on a
  layer of its own (the last on top), with a new seed each, in one undo step. That only makes
  sense with a random seed: while the seed is locked (Advanced › Seed) or the model has a fixed
  one, the status bar warns that all of them would come out the same. The images are rendered
  one after another, not as one ComfyUI batch, so each layer keeps a seed that renders it again
  on its own, and ten big images never need ten times the graphics memory. If one fails after
  others were made (a cloud refusal, a lost connection), the batch stops there and keeps those.

**The status bar** at the panel's foot, under a hairline, says what will be rendered (`Canvas
1920 × 1080 px → 16:9, 1K`), how a generation goes, why Generate is off, or the batch warning.
On its right, for a cloud model, a **cost** icon: its tooltip has the estimate and what the last
image cost (*Est. cost …*, *Last image $0.004*), where the provider says. After an enhancement a
**sparkles** icon says who wrote the prompt; clicking it puts back the one typed.

**Animate (GIF)**, in Advanced under Seed for the models that can (OpenAI's GPT Image 2.6 Sunburst
and Flare, known from the model ID: Settings list *Animation* under Used for), makes a short
animated GIF instead of a still: **Frames** (2 to 16, OpenAI's limit; 9 by default) and
**Interval** (how long each frame shows, 200 ms by default), with the loop's **Time** beside the
box. With an animation layer selected, **Play** at the end of the Animate row plays it on the
canvas (the timeline takes its rate and length, so a GIF saved writes what you saw; click again to
stop), and **Save GIF** (the download icon after it) saves it as one looping GIF without opening
the Timeline panel. Both make a timeline when there is none (it was deleted).
Each video layer plays at its own rate, whatever the timeline's. Say in the prompt
what moves and that it loops. The answer becomes a **video layer** on the Timeline: the timeline
is made for it (as many frames as it has, at 1000 / frame time fps) or grown to hold it, and the
Timeline panel opens on its first frame. Play it there, paint on its frames, and save it with the
Timeline's **Export GIF…** (one looping GIF; File › Export › Render Video asks for a folder and
writes numbered PNG frames). PSD files don't keep the frames or the timeline (the layer is saved
as the frame on screen, and the save says so): save as `.pcraft`, which Save As suggests for a
document with an animation. In Edit › Change it animates the picture (OpenAI's
guide says its edit endpoint takes GIF output; if OpenAI refuses, the error says to try from the
prompt alone). One at a time: the batch menu is off while it is ticked. All frames are drawn on
one sheet of at most 3840 px a side and 8.3 MP, so each frame is smaller than a still (9 to 16
frames: at most 960 px a side); the status bar shows `9 × 928 × 528 px`. OpenAI publishes no
price for an animation, so there is no estimate; the billed cost still shows after it (a 9-frame
720 × 720 loop at low quality cost $0.054 and took 16 s on 2026-11-06). `ai.generate {"animate":
true, "frames": 9, "frameMs": 200}` does the same for agents.

**Alpha Channel** (Advanced) asks the model for a transparent background. It is available for models marked
*Supports a transparent background* in their settings (the GPT Image 2.6 and 2.5 presets have it on), and
for Nano Banana 3, whatever its settings say: of the Gemini models only it can. If a provider rejects
the option, untick it there. Of the local models
**Ming Image** has it on: see *Ming Image* under *Local models*.

## Regions (Create › Regions)

Some models were trained on prompts that place what they describe in boxes. For those, Create
has a second tab beside **Prompt**: **Regions**. It lays the scene out in boxes ("regions"),
each with what goes in it, and the model is told both.

- **Which models.** Only models trained on boxes: **MOSS Image**, **Ideogram 4** and **4.6**,
  **FLUX.3 Klein**, **FLUX 3 Image** (Black Forest Labs' API) and **FIBO 2**. For any other model the
  tab is off, and its tooltip names the ones that can. FLUX.2, Qwen Image, GPT Image, Nano
  Banana and the like read a layout as words ("on the left"); they get the Prompt tab only. The
  choice of tab is kept: pick a model that takes regions and they are back as they were.
- **On the canvas.** While the tab is in front the boxes are drawn over the picture: an outline in
  the region's colour, its fill, a label with its depth and type, and its description. Opening
  the tab gives the pointer to them (it picks the Move tool): click a box or its label to
  select it (the label reaches a box behind others; labels are drawn over every box), drag a
  label or the selected box to move it, and the selected box's corners to resize it. A drag anywhere else draws a new
  box (shown as you drag, in the colour it will get, with its size), over other boxes too, so
  a canvas they already cover still takes one. A new box opens
  for typing at once; double-click a box to type its description again (Esc or Ctrl+Enter
  ends). Picking any other tool hands the pointer back to it; the boxes stay in view until the
  tab is left.
- **In the panel.** **Scene** is the prompt: the whole picture, its setting, light and style.
  Under it, **Regions (N)**: **?** says how it works, then the eye (hides the boxes on the
  canvas, to see the picture; drawing a new box shows them again), copy, clear all and add. Each row
  is a region, front to back: drag a row up or down to change its depth (the top row is in
  front), the pencil (or a double-click on the row) opens its **Prompt** (what goes in the
  box), **Type** (Object, Character, Text), the **Words** of a text
  region, its **Colour** and its **Fill** and fill opacity, one per line under the row (it
  closes when another region is selected or on a click outside it), and the bin removes it.
- **Copy** puts on the clipboard exactly what Generate would send the chosen model: its layout
  format, for the selection's bounds (or the canvas).
- **Kept with the document.** The regions are saved in `.pcraft` files and in PSD and PSB files
  (an image resource of PhotoCraft's own, 4001 `pcRG`, beside the references' 4000, which other
  programs step over), and every change is a History step. A layer generated from them keeps
  them too: **Load from layer** on it puts the scene, the regions and the model back, with the
  Regions tab.
- **The selected layer's layout.** With a layer made with regions selected, the Regions tab
  shows its scene and regions (on opening the tab, and on selecting another such layer while
  it is open), and changes to them, the scene typed included, are kept in that layer in the
  same History step: Load from layer then brings back the layout as last edited, not the one
  the pixels were made from. With any other layer selected the regions are the document's
  alone.
- **The area.** Boxes are in document pixels. A generation is made into the selection's bounds
  (or the canvas): the boxes are taken relative to that area, a box is cut where it leaves it,
  and one wholly outside it is left out.

What each model is sent (every format is the model's prompt, so it goes the way any prompt
goes). No format has a depth field: regions are written back to front, so what is in front
comes last, as the vendors advise for overlaps; saying how they overlap in the descriptions
("asleep on the armchair cushion") helps more.

| Model | Format | Boxes |
|---|---|---|
| MOSS Image | its authors' layout JSON: `summary.caption` and `items` labelled `object`, `character` or `text` (with the words in `text`) | `[top, left, bottom, right]` in pixels from the area's centre (`abs_centralized`, `yxyx`), scaled with the render size |
| Ideogram 4 | its structured caption: `high_level_description` and `compositional_deconstruction` with an empty `background` and `elements` of type `obj` (a character too) or `text` | `[top, left, bottom, right]` on 0–1000 from the top left |
| FLUX 3 Image, FLUX.3 Klein | the scene citing each box as `<obj_N>`, a space, then a JSON array of `{"id", "bbox", "desc"}` rows; text quoted in `desc` (`text reading "…"`) | as Ideogram's |
| FIBO 2 | Bria's VGL: `short_description`, `objects` and `text_render` | `[x, y, width, height]`, 0–1 from the top left |

Tried with renders on 2026-10-31: MOSS Image, FLUX.3 Klein and Ideogram 4 follow the boxes
well. FIBO 2 follows them only roughly (the sky and the sun in place, a lake and a boat well off
their boxes), so the Regions tab says so under the model for it: regions are experimental with
FIBO 2. The caption format the open FIBO 2.0 is trained on (Bria's `bria_vgl`, and diffusers'
examples) places objects in words, `location` and `relative_size`, with no box field; only
Bria's VGL page lists `bounding_box`, "normalized", without saying which model reads it. Still
to check with a render:

- ComfyUI's own Ideogram 4 layout node builds a dictionary, not text; whether the same JSON as
  text through the text encoder is followed as well is to be seen.
- FLUX.3 Klein runs here without its prompt upsampler, which Black Forest Labs say layouts are
  weaker without.
- Whether MOSS Image draws later items over earlier ones.

All of them treat boxes as guidance, not as clipping: objects spill past their boxes, and very
small boxes may be dropped.

## Filling a selection (Edit › Change, with an inpainting model)

Repaints part of a picture: on **Edit › Change**, with an inpainting model chosen, select what
to replace on a pixel layer, describe what belongs there, press **Generate**.

1. Choose the **pixel layer** that holds the image, and make a **selection** on it (Marquee,
   Lasso, a feathered selection). Both are needed: without a selection, or on a layer that is
   empty there or is not pixels (type, shape, adjustment, group), Generate is off and the panel
   says which.
2. The model is sent that layer around the selection and a mask of the selection. It paints
   inside the mask and sees the rest, so the light, perspective and colours carry over. The
   mask is **all of the selection, grown a little past its edge**: 16 rendered pixels (a cell
   of the newer models' latent grid) or 2% of the selection's longer edge, whichever is more,
   then fading out over 16 pixels or 3% more. So a selection drawn tightly round a thing takes
   all of it, its edge and soft shadow too, and what is painted joins the picture outside the
   selection. (Until 2026-12-13 the mask faded in over the outer eighth of the selection, which
   kept part of whatever was near the selection's edge: a car selected tightly left a bit of
   itself behind.) The dedicated inpainting models and the cloud models that take a plain mask
   are given the selection as it is.
3. The result is a **new layer** above, masked by the selection grown as the model painted it.
   The layer you selected on is not changed; hide or delete the new one to compare, or paint on
   its mask to blend the edge.

**The mask tools** under the prompt mark what to repaint without leaving the panel:

| Button | |
|---|---|
| Rectangle, Ellipse | the marquee tools: drag on the picture. Shift adds to the selection, Alt takes away |
| Brush | paint what to repaint. It shows as a red tint over the picture (it is Quick Mask, started empty, with the tint over the selected part), and starts from the selection there is |
| Eraser | paint out what should stay |
| − size + | the brush's size, for the brush and the eraser |
| Bin | clear the mask |

While the panel's brush is on, the Brush and Eraser paint the mask in and out whatever the
foreground and background colours are. **Generate** turns a painted mask into the selection
(switching to Rectangle or Ellipse, or pressing Q, does the same), and the selection becomes the
new layer's mask as before. Any other way of selecting works too: the Lasso, Select › Subject,
a saved selection.

- **How much of the picture around the selection the model is shown** is not a setting: half
  the selection's longer edge on every side, or more for a small selection, so the area shown
  is at least 512 pixels on its shorter side where the canvas has room (`ai_cmds::auto_context`).
  The model has to see what is around a thing to take it out, and to match the light of what
  it adds; it paints only inside the mask, so what it adds stays there. The panel shows the
  sizes (`Selection and context 720 × 760 px → 992 × 1040 px`). Automation may still ask for
  `"context"` (a share of the longer edge, 0 to 4).
- A fill paints the selection afresh. It has no Strength setting since 2026-12-13 (the panel's
  Advanced and Edit › Fill's settings had one); automation may still send `"strength"`.
- Change lists the inpainting models and any other model ticked **Supports inpainting**, next to
  the edit models. Inpainting models are not offered on Create or for Restyle: they can't
  generate from a prompt alone.

**Which models.** Inpainting needs a model that knows where the selection is. Three are made
for it, the ones behind ComfyUI's own inpainting templates (in ComfyUI: **Templates ›
Inpainting** downloads their files); the **Inpainting** filter of Manage Models
lists them, **Add Model** offers them, and **Scan Server** adds the ones your server has files for:

| Model | Files | How it is run |
|---|---|---|
| FLUX.1 Fill Dev | `flux1-fill-dev`, two text encoders (`clip_l`, `t5xxl`), `ae` VAE | *Inpaint Model Conditioning* (picture and mask as conditioning), guidance 30, KSampler |
| FLUX.1 Fill OneReward | `flux.1-fill-dev-OneReward-transformer`, same encoders and VAE | the same graph. For object removal, set its LoRA to `removal_timestep_alpha-2-1740` and prompt what to remove |
| Qwen Image + InstantX ControlNet | `qwen_image_fp8_e4m3fn`, `qwen_2.5_vl_7b`, `qwen_image_vae`, and the ControlNet `Qwen-Image-InstantX-ControlNet-Inpainting` | *ControlNet Inpainting (AliMama) Apply* with the picture and mask, AuraFlow shift 3.1, CFG 2.5 |

They are given the selection as their mask as it is. **FLUX.2** (Klein, Dev) is not an
inpainting model but an edit model, and inpaints as well as they do: it is given the picture as a
reference (*Reference Latent*) and the selection grown past its edge as the mask. The list shows
it under all three filters. A change with it is by instruction; to have it fill the selection this
way, set **Advanced › Method** to **Fill the selection**.

Every other model can be tried by ticking **Supports inpainting** in its settings, and is run
by encoding the picture and denoising only the masked part (*Set Latent Noise Mask* with
*Differential Diffusion* and the fading mask). They are not told where the selection is, and it
shows. Tried against ComfyUI 0.39 with the same picture, selection and prompt (add an animal to
a meadow):

| Model | Result |
|---|---|
| FLUX.1 Fill Dev, FLUX.1 Fill OneReward, Qwen Image + InstantX, FLUX.2 Klein | the subject whole inside the selection, in the scene's light |
| Z-Image, Krea 2 | the subject inside the selection, on a background of its own |
| FLUX.1 Dev, Qwen Image | good at replacing a surface; a new subject brings its own surroundings |
| Ernie Image, HiDream I1 / O1, Ideogram 4 | seams, or a different scene in the box |

Instruction edit models (Qwen Image Edit, Z-Image Edit) have no built-in workflow: use a custom
workflow for them.

Cloud models are off for inpainting unless ticked. OpenAI's GPT Image models are sent the
picture and the mask (their image edit endpoint); Gemini has no mask input and is given the
picture and the mask as a second image. Both tend to repaint more than was asked; the new
layer's mask hides what falls outside the selection. Nano Banana 3 takes a mask of its own: see
below.

## Restyling (Edit › Restyle)

Redraws a picture following the prompt (image to image): the model starts from the picture
instead of from noise, so its composition carries over. The result is a new layer; the source is
not changed.

- **Source** is the picture to redraw:
  - a **layer** of this document that has pixels (an empty layer is not offered). It is redrawn
    where it is: inside the selection when there is one, else over the layer's own pixels.
    Unasked it is the active layer.
  - another **open document**, as it shows (all its layers together; an empty document is not
    offered). It is fitted to the selection's bounds, or the whole canvas: scaled to cover the
    area and cropped to its shape.
- **Strength** is how far the result may depart from the picture (60% unasked). Low keeps its
  shapes and colours and changes the surface; high keeps little more than the composition; 100%
  ignores it. Local models only: it is how much of the sampler's schedule is run on the encoded
  picture (the *denoise*). Turbo models with a handful of steps move in coarse jumps: 60% of
  four steps is two.
- With a selection, the selection becomes the new layer's mask, as for a generated image.
- Every model that generates is offered (not the inpainting models). Cloud models are sent the
  picture and the prompt (OpenAI's image edit endpoint without a mask, Gemini with the picture
  attached) and have no strength.

Tried against ComfyUI 0.39 on one picture ("a watercolour painting of …"): Z-Image Turbo at 35%
keeps the picture and changes its surface, at 60% redraws it in the same layout; Krea 2 Turbo at
60% gives a watercolour of the same scene; FLUX.2 Klein (four steps) changes little at 60%.

## Changing by instruction (Edit › Change, with an edit model)

Changes a picture the way you say: "make the jacket red leather", "replace the apples with
oranges", "put the scarf from image 2 around her neck". An edit model is shown the picture whole
and renders a new one from it; the result is a new layer, and the source is not changed.

- **Source** is the picture to change ("image 1" to the model): a **layer** with pixels (the
  active one unasked), **Document (visible layers)**, or another **open document** (fitted to
  the selection or the canvas, as for a restyle).
- **A selection scopes the edit** (crop, edit, composite). Only the selection's bounds, with the
  picture around them (as for a fill, above: half their longer edge, more for a small
  selection), are sent to the model, and a local model is told to paint the selection grown a
  little past its edge (as for a fill). Its answer goes back there on a layer masked by that
  grown selection. So everything a little way outside the selection stays
  exactly as it was (edit models redraw the whole picture they are given, and it drifts a
  little), and a large picture is edited near its own resolution instead of being rendered at a
  megapixel and scaled back up. Feather the selection for a soft join. Without a selection the
  whole source is sent and the result has no mask. The mask tools under the prompt mark the
  part to change as well: a painted mask becomes the selection when you press Generate.
- **Nano Banana 3 paints only inside the selection.** It is the one cloud model told where to
  paint: it is sent the picture and the selection as a mask (white where it may paint), each
  marked as what it is, and the prompt as you typed it. Its change stays in the selection
  instead of being cut out of a repainted picture, so what it paints fits the edge; it may
  redraw a little past it (up to 11 px at 1K on 2026-12-10, about 80 px in a 2K test before),
  which the layer's mask hides. A
  thin strip is sent at least 512 pixels across, as Google requires. It takes 12 references.
  It is sent as much around the selection as the others, and told to paint the selection
  grown past its edge, without the fade.
- **Image 2, Image 3, …** are pictures the instruction may refer to, chosen from the same list
  (open a file to refer to it). Name them in the instruction as the rows do. A document keeps up
  to fifteen, and their chips wrap onto more rows; most models take three, Qwen Image Edit two
  SenseNova U1.6 four and MiniMax H3 Image fifteen. When the document keeps more than the model takes, @mention the
  ones to send (Generate says so). They are sent at their own size, brought to between a quarter
  of a megapixel and one.
- **Quality** (Advanced) is how much of a local model's schedule to run: **Draft** about a quarter of its
  steps (four at least), to try an idea in seconds; **Standard** the steps it is set up with;
  **Detail** a fifth more, for hands and fine detail. A cloud model's quality is in its settings.
- **Alpha Channel** as on Create (cloud models that support it; an edit with Ming Image comes
  back opaque).
- The models offered are the ones that edit: **Qwen Image 2.1**, **FIBO 2**, **MiniMax H3 Image**,
  **SenseNova U1.6**, **Ming Image** and **FLUX.2** (which also generate), **Qwen Image Edit** 2509 / 2511 (which do nothing else; Scan Server adds them, with
  their four-step Lightning LoRA when the server has it), and cloud models (OpenAI's image edit
  endpoint, Gemini with the pictures attached).
- An all-in-one Qwen Image Edit merge (one file with the diffusion model, text encoder and VAE,
  such as Phr00t's Qwen Image Edit Rapid AIO) goes in `models/checkpoints`: Scan Server adds it as
  Qwen Image Edit loaded from that checkpoint, at four steps, CFG 1 and euler_ancestral / beta.
  In the model manager its **All-in-one checkpoint** row replaces the three separate files. Qwen
  Image Edit with Qwen Image 2.1's text encoder or VAE is refused with what to change, before
  ComfyUI fails on a tensor shape.

Tried against ComfyUI 0.39 on one 1232 x 816 picture (RTX 4090): Qwen Image 2.1 recolours a
blouse in 16 s and replaces the fruit in a selected bowl in 11 s, with nothing outside the
selection changed; with a reference ("the scarf from image 2") a Draft takes 9 s. FLUX.2 Klein
(four steps) does the selected replacement in 11 s. Qwen Image Edit 2509 recolours the blouse in
19 s but shifts the whole picture a little, which is what the selection is for. Qwen Image Edit
2511 (the 38 GB bf16 file) does the selected replacement in 41 s, loading included; it shifts
the picture too, and with a hard-edged selection that shows as a seam along the selection's
edge where the picture has detail. Feather the selection with those two models.

**Edits by Qwen Image 2.1 are put back in place.** It gives the whole picture back a few pixels
off, moved, a little stretched and, at larger sizes, bent, by another amount for every seed. The
size it is sent is not the cause: the picture is the size it renders, and its VAE alone moves
nothing. So LayerShop compares the edges of the result with those of the picture that was sent,
tile by tile, and moves the result back where most of them agree. An edge counts whatever its
colour, and what was added, taken out or moved is left out of the count.

| Rendered at (one street, 1920 x 1080; blue scooter or tram removed, three seeds) | Middle off by, before | After | Worst twentieth, before | After |
| --- | --- | --- | --- | --- |
| 1 MP | 0.6–2.5 px | under 0.05 px | 1.1–3.9 px | 0.1–0.2 px |
| 2 MP | 2.2–2.8 px | under 0.05 px | 3.2–4.7 px | 0.3 px |
| 4 MP | 3.6–4.7 px | under 0.05 px | 4.4–7.7 px | 0.6 px |

- With a selection, only what the model painted is compared and moved, fading out with the mask.
  The same edit in a selection was 0.2, 0.8 and 3.0 px off, and is now under 0.1 px.
- An edit that changes nearly everything (a restyle, another scene) has too little left to
  compare and stays as it came. So does an outpainting, which is joined to the picture by its
  overlap (below).
- It takes under half a second at 4 MP. `ai.generate` returns how far off the middle was as
  `drift`, in rendered pixels.

**Outpainting with Qwen Image 2.1** (a selection over empty pixels beside a picture, from the
Edit tab or Edit › Fill's AI Gen, with any prompt or none) needs no special wording:

- **The picture stays in place on the whole area**, on white, as image 1. The model lines its
  result up with image 1 only when that is the size it renders (ComfyUI's node: "any other size
  shifts the edit"). The picture cut to its bounds came back out of register with itself, by an
  amount that changed with the render size.
- **It is told to replace the empty border**, in a sentence put before the prompt. Shown margins
  without that, it gave them back as they went: white, grey, blurred or transparent.
- **It overlaps the picture.** The model repaints 64 rendered pixels into it, and the new layer's
  mask goes past the selection and fades out over the first 32 (less on a small picture). The
  rest of the picture is untouched.

Tried on one 1283 x 1088 room on a 1490 x 1280 canvas (ComfyUI 0.45.0, RTX 4090, about 25 s):
the jump across the seam fell from 37.6 to 0.6–2.7 (thousandths of full brightness, above what
neighbouring pixels differ by), through Fill with an empty prompt and with "expand" on two seeds.
The other edit models still get the picture alone.

## Removing the background (Edit › Remove BG)

Runs on this computer, with nodes that ship with ComfyUI. Nothing is uploaded, and by default the
result is a layer mask, so no pixel is deleted. One undo takes it away. Or, with a Google Gemini
key, it runs in the cloud with Nano Banana 3 and nothing to install (see *In the cloud* below).

Two kinds of model work together, because none does both jobs:

| Model | Job | Takes | Size | Licence |
|---|---|---|---|---|
| BiRefNet General | Cuts the edge of photos | The picture alone | 444 MB | MIT |
| Lucida | Cuts the edge of graphics, logos, text, glass | The picture alone | 885 MB | MIT (its README warns that some training data is research-only) |
| RMBG 3.0 (optional) | Cuts the finest edges: single strands of hair, fur, soft detail | The picture alone | 8.41 GB, plus its 4.86 GB text encoder and 336 MB VAE if missing | CC BY-NC 4.0: non-commercial unless licensed from Bria |
| SAM 3.1 (optional) | Finds which object to keep | Words or clicks | 1.75 GB | SAM License |

**Keep** says what stays:

- **Main subject**: the matting model decides. No SAM needed. ComfyUI's node squeezes what it is
  shown into a 1024 px square, so when the subject fills at most 85% of the layer it is cut a
  second time from a crop around it.
- **Inside selection**: a rough selection or painted mask. The model is shown that part, and its
  answer may reach a little past the outline, for hair. No SAM needed.
- **Describe it**: SAM 3.1 finds a short noun phrase. An instruction is reduced to one ("keep the
  couple, remove everything else" asks for "couple").
- **Click on it**: click what to keep, Alt-click what to leave out, click a dot to take it away.
  Clicks and a description are separate ways to ask, because ComfyUI's node adds together what
  each finds, so a click could not take anything away from a description's answer.

With SAM, the picture is cropped to the object before the matting model sees it, so a small
subject is cut at the model's full 1024 px. SAM decides the shape. Near its outline the matte's
softer edge is used where the two run together; where they part by more than a few strands of hair
(the matte also took what stands on the object, or what is behind it), SAM's edge is kept, moved
onto the picture's own edge with a guided filter. If the matting model covers less than a quarter
of SAM's object, SAM's mask is used throughout and the result says `"matted": false`.

Clicks on a part of the layer that shows nothing are ignored. If none is left, or the layer is
empty, the panel says **Nothing to remove** and asks for the layer holding the object.

**Type** chooses the matting model: Photo (BiRefNet), Photo, finest edges (RMBG 3.0), or Graphic,
logo or glass (Lucida). RMBG 3.0 is never the default because of its licence. It is a four-step
diffusion model on ComfyUI's native Fibo 2 nodes (`TextEncodeFibo2`, no custom nodes), run as
ComfyUI's own template runs it: the fixed matting instruction, Euler, CFG 1. It renders about one
megapixel in the picture's shape, with sides in multiples of 16 so the engine does not crop it. On
an RTX 4090 a cut-out took about 8 seconds, against 3 for BiRefNet (2026-11-23).

**In the cloud** (Type › Any, in the cloud): Nano Banana 3 does both jobs, for every Keep, with a
Google Gemini key and nothing installed; the picture is sent to Google and billed per picture
(about $0.05 at 2K, the size set for it in the model list). It is sent the layer, or the part
around a selection, and asked for it on a transparent background: the main subject, or what was
described. For clicks it is also sent the same picture marked with dots (green on what to keep,
red on what to leave out) and told which is which. It answers with a transparent picture in place
(it renders in size classes, so the answer is resampled to the size sent). Only that answer's
alpha is used, as the mask over the layer's own pixels: the model redraws what it keeps a little,
and Remove BG does not change the layer. A selection holds its answer as it holds a matting
model's. The result says what it cost (`cost`). `ai.removeBackground` takes it as
`model: nano-banana-3`.

**Output** is a layer mask, a new layer (the original is hidden) or a selection. **Clean edge
colours** takes the old background's colour out of soft edges; those are new pixels, so the result
is a new layer.

The models are installed from Preferences › Generative AI › Remove BG, pinned with checksums in
the setup's manifest. They are not part of the wizard's presets. SAM 3.1 comes from Comfy-Org's
ungated safetensors: Meta's own download needs manual approval and is a pickle, which the setup
refuses. The page shows its licence before installing. An engine installed before this feature
gets its model paths rewritten (and is restarted if idle) on the first cut-out.

RMBG 3.0's CC BY-NC 4.0 licence is outside the Craft allowlist. It is in this fork at the fork
owner's decision (2026-11-23), like Fibo 2, as an optional download from Bria's ungated
`briaai/RMBG-3.0-Comfy`. Do not propose it upstream without a maintainer's approval.

Not offered: **BEN2** and **FeyNoBg** are not loadable by ComfyUI's native node, and the node pack
that runs them is GPL-3.0. **BiRefNet HR-matting** loads, but the native node runs it at 1024 px
rather than the 2048 px it was trained at, so it needs a side-by-side test first.

## Upscaling (Edit › Upscale, Image › AI Upscale)

Makes the active pixel layer, or every pixel layer of the image, 2, 3 or 4 times larger on this
computer, with detail a model adds instead of the blur of resampling. It runs on nodes that ship
with ComfyUI (Kandinsky ImageSR and Steppe on pinned node packs, below); nothing is uploaded. One undo takes
it away. Image › AI Upscale… opens the tab on the whole image.

Under the model menu, a card says what the chosen model is for; a non-commercial one adds a warning
line with its licence, and **Compare the models** opens the website's guide to them
(`links::UPSCALE_GUIDE`; also on the Preferences page). Errors on the AI pages and in the setup
show on a dark red card with an alert mark (white text, at least 7:1 contrast), selectable to copy.

A running AI job's bar fills only while its message counts the work ("step 6 of 20", "tile 3 of
6"). Starting the engine, loading a model and waiting on a server can't say how far they are: the
bar shows a band gliding left and right instead, in the panels and in the job's progress card
(which then shows no percentage).

**Upscale** chooses the target: **Layer: <the active layer's name>** or **Whole image**. For one
layer, **Result** says what grows:

- **Grow the image** (the default): the canvas and every layer scale as Image › Image Size does
  (Lanczos), and this layer then takes the model's colours. What a user of other editors expects
  from "upscale": the picture gets bigger.
- **Layer only**: the layer alone gets larger on the same canvas, around its centre, as Free
  Transform would scale it. A position-locked layer is refused before the model runs.
- **Free scale**: a scale-only box opens on the layer (Content-Aware Scale's box: handles, X, Y, W
  and H in the options bar, no rotate, skew or warp). Drag it to any size, to another
  aspect ratio too, and press Enter (or Upscale in the panel; Esc or Cancel closes it). The model
  runs at the smallest of its scales that reaches the box along the side that grows most (its
  largest past that), and Lanczos takes the result onto the box. A box no larger than the layer
  runs nothing and says so. The options bar and the panel say which scale the model will run at.
  Closed (Esc, another tool), **Show Scale Transform** under Result brings it back. While the model
  runs, the resampled preview stays where the box put it, without the box, until the result lands;
  a refused run opens the box again.
  For agents: `ai.upscale {"result":"free","x","y","width","height"}` (with `from`, the frame
  mapped onto the box; without, what the layer shows). The box frames what the layer shows: its
  pixels at least 2 % opaque, so a faint haze a cut-out left over the canvas doesn't stretch it.
- **AI in Free Transform**: Free Transform's task bar has an **AI** toggle, greyed out until an
  upscale model is installed or when the box isn't one whole pixel layer without a selection. With
  AI on, Done on a box that makes the layer larger runs the same free scale onto the box (a smaller
  box is an ordinary transform), and the box only scales: turns, flips, skew and warp are refused
  until AI is off. The **⋯** beside it picks the model from the installed ones, or opens
  Preferences › Generative AI › Upscale, whose radio buttons choose the same model
  (`integrations.ai.upscale.transformModel`); the toggle is kept (`transformAi`). The panel's
  Free scale opens the box with AI on and its own model and creativity. With Free scale chosen,
  the panel's model and Free Transform's are one choice: picking it in the panel sets the
  preferences', picking it in the preferences or the ⋯ menu sets the panel's (an installed model
  only; one not installed yet stays the panel's, for its install prompt).

**Whole image** upscales every pixel layer, hidden ones and those in groups too. Type, shapes and
smart objects grow with Image Size's rules and lose no detail, since they are drawn again at the
new size. An image with no pixel layer is refused and pointed at Image Size.

| Model | Kind | Size | Licence |
|---|---|---|---|
| SeedVR2 3B (default) | Restores as it enlarges: one diffusion step, faces kept | 3.46 GB, plus its 501 MB VAE | Apache-2.0 |
| SeedVR2 7B | The same, more faithful; a 12 GB card | 8.33 GB, plus the VAE | Apache-2.0 |
| Kandinsky ImageSR 2.0 | Restores, 2× or 4×, from faithful to creative; a 12 GB card | 10.25 GB, plus the FLUX.1 VAE (335 MB) | MIT (the VAE Apache-2.0) |
| Steppe | Adds detail in one quick step on FLUX.2 VAE latents, 2× or 4×; for pictures from 256 px up | 385 MB, plus the FLUX.2 VAE (336 MB) | MIT (the VAE Apache-2.0) |
| Nomos WebPhoto (RealPLKSR) | Fast: photos from the web or a phone, cleans compression | 30 MB | CC-BY-4.0 |
| Nomos HAT-L | Fast: the sharpest of the networks, slower than the others | 165 MB | CC-BY-4.0 |
| Real-ESRGAN x4plus | Fast: anything, on a small card | 67 MB | BSD-3-Clause |
| NomosUni SPAN | The fastest and smallest | 4.5 MB | CC-BY-4.0 |
| UltraSharp V2 (optional) | Fast: AI art, illustrations, renders | 140 MB | CC BY-NC-SA 4.0 |
| SUPIR (optional) | Invents new texture with SDXL: the most detail, can change faces | 2.66 GB, plus SDXL base 1.0 (6.94 GB) | SUPIR licence: non-commercial |

The networks run on `UpscaleModelLoader` and `ImageUpscaleWithModel` (Spandrel). All of them are
4×; at 2× or 3× ComfyUI scales the 4× answer down with Lanczos. SeedVR2 runs as ComfyUI's own
template does (`SeedVR2Preprocess`, tiled VAE, `SeedVR2Conditioning`, one Euler step), with its
colours matched back to the picture's in Lab, which also keeps tiles in agreement. SUPIR is
ComfyUI's native `ModelPatchLoader` and `SUPIRApply` on SDXL base 1.0, with Kijai's pruned
safetensors of SUPIR-v0Q (the authors' file is a pickle), 30 steps of DPM++ 2M Karras at CFG 4 and
a fixed quality prompt.

**Kandinsky ImageSR 2.0** (Kandinsky Lab, November 2026) is a one-step diffusion upscaler at 2× or
4× without a text encoder. Its **Creativity** slider, Faithful to Creative, picks one of the model's
nine calibrated levels (0 to 8, 4 by default, `creativity` in `ai.upscale`): faithful keeps faces,
fine detail and lettering; creative lets it add texture of its own. ComfyUI has no nodes for it
(its baked per-timestep tables replace the text tower, and 0.45.0's Kandinsky 5 loader can't read
it), so it runs on the community pack **KSR-Unofficial** (the-aSak, MIT; `KandinskySRModelLoader`
and `KandinskySRUpscale`, on ComfyUI's own memory management, no Python packages of its own). Its
weights are hmdlsk's single-file merge of the official release, byte for byte, and the VAE is the
FLUX.1 one Z-Image already pins.

Its node pack is one of the two installs that add code to the engine (Steppe's is the other). Its
files come from `raw.githubusercontent.com`, which the downloader allows beside Hugging Face and
GitHub releases; each is checked against its pin. The fork owner chose it (2026-11-28) over a
GPL-3.0 pack, which the clean-room rule keeps us from reading. The pack is pinned in
`photocraft_aigen::upscale::KSR_NODES`: one commit, and each of its ten runtime files with its size
and SHA-256 (pictures, workflows and tools are not installed). It was read before it was pinned: it
imports only torch, safetensors, tqdm and ComfyUI, loads weights with `safe_load`, reaches no
network and writes no file. Pin a new commit only after reading it again. The pinned pack is never
in the weights manifest, which stays weights-only. Install puts it under `custom_nodes/` of each
engine File › Set Up Local AI installed and stops the running engine, so the next upscale starts it
with the nodes; an engine upgrade shows Kandinsky as not installed until Install fetches the pack
again. A ComfyUI of the user's own gets no nodes from LayerShop: Install says to add KSR-Unofficial
with its manager, and a run without it says so too.

**Steppe** (TensorForger, November 2026, MIT) is a small generative upscaler that works on the
latents of the FLUX.2 VAE rather than on pixels. The engine encodes the tile (`VAEEncode`), runs one
`SteppeUpscaleLatent` pass for 2× or two on the latent for 4×, and decodes once (`VAEDecode`; a
tiled decode took about three times as long).
Each pass is one step at the maker's recommended detail (`hff` 0.9); there is no slider. The answer
drifts in colour and contrast, so it is matched back to the picture's in Lab, as SeedVR2's is. It uses the
200M one-step weights and runs on its maker's node pack **ComfyUI-Steppe** (MIT), pinned in
`photocraft_aigen::upscale::STEPPE_NODES` and installed as Kandinsky's is. The pack was read before
it was pinned: it imports only torch, safetensors and ComfyUI. It would reach Hugging Face to fetch
a missing released model, or to look for a newer one whenever a file under its released name is
loaded, so the weights are saved as `latent_upscale_models/steppe_flux2_200M_1step.safetensors`,
a name of LayerShop's own, and it does neither.

What it does here (2026-11-29, one portrait): from 256 px up it keeps a face; on a 128 px one it
breaks the eyes, nose and mouth, at 2× as at 4×, where SeedVR2 restores them. Enlarging such a
picture first only gives a blur. So under 256 px on its shorter side (`UpscaleModel::min_side`)
the panel's model card and Free Transform's note warn, and `ai.upscale` returns a `warning`; it
runs all the same. The maker reports that small text is a weak spot too (not tried
here).

**How a layer is sent.** A model has no transparency and a card has a limit, so the engine sends
the layer a tile at a time: up to 4096 px of answer for a network (ComfyUI tiles again inside),
2048 for SeedVR2 and Steppe, 1280 for SUPIR. Tiles overlap by 16 px (networks) or 32 px (diffusion) of the
picture sent, are blended across the overlap, and are sent at the same seed. Each tile is the
layer's colours with its empty part filled by the colours around it, its sides padded to multiples
of 16 so neither SeedVR2 nor SDXL changes its size. The model's answer gives only the colours:
transparency, the layer mask, a vector mask, effects, blending and clipping are what resampling or
the transform makes of them, so any layer can be upscaled. Any colour mode and depth too: the model
sees 8-bit sRGB, and its colours are written back in the layer's own mode and depth. With Grow the
image, only what shows on the canvas goes to the model; pixels past the canvas are resampled.

The models are installed from Preferences › Generative AI › Upscale, pinned with checksums in the
setup's manifest (they are not in the wizard's presets). The engine reads three more folders for
them, `upscale_models`, `model_patches` and `latent_upscale_models`; an engine installed before
gets its model paths rewritten on the first upscale, as Remove BG does.

UltraSharp V2 and SUPIR are outside the Craft licence allowlist. They are in this fork at the fork
owner's decision (2026-11-27), optional and never the default, marked non-commercial in the panel
and on the page. Do not propose them upstream without a maintainer's approval.

Not offered: **VOSR 2.0** needs custom nodes. The 4× **UltraSharp** (V1) is the same licence as V2
and superseded by it.

The way a layer is sent (colours filled where it is empty, transparency taken from the layer) and
the use of ComfyUI's built-in upscale nodes come from Daniel's upscale proposal (fork PR #13, by
@danielveresbelgium), reused with his permission. Thank you, Daniel.

## Splitting into layers (Edit › Split, Layer › AI Split into Layers)

Takes the active pixel layer apart in the cloud with Nano Banana 3: a background with what stood
on it painted out, and one layer for each object or piece of text, from the back to the front. The
layers go in a new group above the layer, named after it, and the layer is hidden, not deleted. One
undo takes it all away. It needs a Google Gemini key, and the picture is sent to Google.

- **Layers** is how many, the background included: Auto (the model chooses, 3 to 6) or 3 to 6.
- **What the layers are** lists the objects, back to front, separated by commas (at most five).
  The model is asked for them in that order, and the layers get those names; without a list it
  picks the main objects and the text, and they are named Object 1, Object 2, ….
- **Keep the original pixels** (on by default): each object's layer keeps the layer's own pixels
  where the object is solid and nothing in front of it covers it, and the background keeps them
  wherever no object covers it. The model's pixels are used only at soft edges and for what was
  hidden; shadows are made from the picture (see Shadows below). So the group looks as the layer
  did. Off, every layer has the model's pixels, which it redraws a little.

The model repaints the whole background, a shade off from the picture (lighter, in testing). So
that what it filled in doesn't show as a patch once an object is hidden or moved, the fill is
shifted to meet the layer's own pixels around it (the difference there, spread smoothly across
it) and fades into them over a few pixels past each object's outline. Its texture is the model's:
a pattern, such as tiles, doesn't always continue exactly.

How it works. The layer is padded with grey to the nearest aspect ratio the model renders, and
sent at 2K through the Interactions API as a lossless PNG with a transparent background asked for.
The prompt follows Google's form for a split ("Decompose this image into N separate full-canvas
registered layers: (1) the clean background…") and asks for each object's cast shadow on its own
layer; without that, the background paints the shadows out and no layer has them. The answer is
one picture for each layer, full size and in place. Each is stretched back over the padded area
and cut to the layer. A split waits at least 300 seconds, whatever the timeout in Preferences says;
in testing (2026-12-10) a five-layer split of 4 megapixels took 96 seconds.

A layer the model drew somewhere else, or redrew (its solid pixels differ from the layer's by more
than about 12% on average), keeps the model's pixels even with Keep the original pixels on: the
result lists it under `redrawn`.

**Shadows.** The model doesn't always do as asked with shadows. On some pictures it cuts the
objects out hard and paints their shadows out of the background (a breakfast table, 2026-12-11);
on others it draws them far too faint, or dithered, or shorter than they are (a mug in low sun).
The layer's own pixels still have the shadows, so PhotoCraft finds them. Near each object, and
along any shadow the model drew for it, where the picture is darker than the model's background,
that darkness is the object's cast shadow (shared smoothly between two objects where their
shadows meet). The model's own shadow pixels say only where a shadow is, never how dark.

With Keep the original pixels on, each shadow goes on its object's layer and comes out of the
background, and the group still looks exactly as the layer did:

- Under a light shadow the background keeps the picture's own texture, lifted, colour channel by
  colour channel, to the model's light (a shadow is warmer or cooler as well as darker).
- Under a deep shadow the model's background takes over. Lifting a deep shadow's pixels would
  bring up a colour the light never had: on a wooden table, the warm light the wood throws back
  into it, which came out bright orange.
- The shadow on the object's layer is as dark, and in the colour, that this needs.

Off, the shadows go on the object layers in black over the model's background. The result lists
the layers that have a shadow under `shadows`.

What the shadows can't tell apart: darkening that spreads further than a shadow reaches, and
that the model didn't draw a shadow for (light falling off across a table), is left in the
background. A shadow that falls on another object stays in that object's pixels.

**Cost.** The tab shows an estimate before the run: each picture of the answer is billed (about
$0.05 at 2K), with the picture sent and the model's thinking on top. A five-layer split at 2K was
billed about $0.29 (2026-12-10). The result says what the split cost (`cost`).

`ai.splitLayers` takes `layer`, `layers` (a list, or a string split at commas), `count` ("auto" or
3 to 6), `pixels` ("original" or "model") and `size` ("1K" or "2K"; 4K is not offered, since six
4K pictures are more than an answer may hold).

## Model presets

A preset is a named set of one model's settings, such as "Max Quality" or "Max Speed", to switch
to with one choice. The model stays one entry in the panel's model list, however many presets it
has.

- **Made in the model's settings** (Preferences › Generative AI › Manage Models): set the model up,
  then **Save as Preset…** and give it a name. Saving under a name a preset already has replaces
  it. **Load Preset** lists the model's presets: choosing one puts its settings on the model, and
  the bin beside each deletes it. Both change the dialog's copy, so Cancel undoes them.
- **Picked in the panel**: **Presets**, beside Style, lists the presets of the model in front and
  ticks the one whose settings the model has now; the button then shows its name. With none saved
  it looks unavailable, and still opens to say what presets are and where to make one.
- **What a preset holds**: every setting but those that make the model what it is: its name,
  architecture, model ID, custom workflow, whether it is offered and for inpainting, and its LoRA
  library. So it holds the files, speed LoRA, sampling, steps, CFG, seed, negative prompt, render
  size, and for a cloud model its quality and image size. A setting added in a later version keeps
  the model's value when an older preset is loaded.
- **Reset to Defaults** keeps the presets. They are saved with the model in the preferences
  (`integrations.ai.models[].presets`).

## LoRAs

A LoRA is a small file of changes to a model's weights that steers it to a style, a character or
a subject. LoRAs are made for one model: a FLUX LoRA does nothing to Qwen Image (ComfyUI only
says so in its console, as "lora key not loaded"). So each local model keeps its own list.

- **Set up once, in the model's settings** (Preferences › Generative AI › Manage Models, the
  model's **LoRAs**): **Add LoRA**, then choose its file from the server's `models/loras` (Scan
  Server lists them, subfolders and the folders of ComfyUI's `extra_model_paths.yaml` included;
  until then the file is typed). Each has a **name** (empty: one made from the file,
  `ghibli_style-v2.safetensors` is "ghibli style v2"), the **strength** it starts at, and its
  **trigger words**. Many LoRAs only show their effect when the prompt has the words they were
  trained with; those are added to the prompt the model is given (`, ink drawing`), unless the
  prompt has them already. The layer keeps the prompt as typed.
- **Added per generation, in the panel** (Advanced › **LoRAs**, local models that take them): **+**
  lists the model's LoRAs; each added one has a **strength** slider and field from −10 to 10 (it
  starts at the strength the model's settings give the LoRA; 1 as it was trained, and below 0
  steers away from what it learnt), an **eye** that
  leaves it out without removing it, and a **bin**. Up to five. What was added is kept for each
  model, so a model comes back with its own.
- **The order doesn't matter.** Each LoRA adds its changes to the weights, and a sum is the same
  in any order, so the list stays in the order LoRAs were added. A LoRA at strength 0 is left
  out of the graph.
- **In the graph** each is a `LoraLoaderModelOnly` after the model's speed LoRA, as ComfyUI's
  templates chain them. A **Checkpoint (SD / SDXL)** model gets `LoraLoader`, which changes the
  text encoder as well, at the same strength: those LoRAs were trained on both.
- Not for cloud models, custom workflows, or HiDream O1 (which loads a checkpoint with a graph of
  its own).
- **Load from layer** brings back the LoRAs a layer was made with, with their strengths. The layer
  keeps them (`generation.loras`) in PSD and `.pcraft` files.

## Setting up local AI (the wizard)

**File › Set Up Local AI…** installs everything local models need, for someone who has never
heard of ComfyUI: a private copy of ComfyUI with its own Python, and the model files. No
terminal, no Python install, nothing added to `PATH`, no administrator rights. Desktop only, and
installing the engine is Windows only for now ("Use my ComfyUI" works on any desktop).

It opens from four places: the File menu; **Preferences › Generative AI › Engine**
(**Set Up Local AI…**, or **Repair** and **Remove Local AI…** once set up; **Download
Models…** is on the Model Folders page;
the dialog is saved first); the line under Generate in the AI Gen panel, until local AI is set
up; and by itself, once, on the first launch after installing (`--setup-ai` on the command line
opens it at any launch; an app started with `--control` is not asked). It is a window, not a
dialog: the editor stays usable beside it.

**I'll Set It Up Myself**, on the wizard's first screen and in the AI Gen panel when no model is
ready, is for someone who runs their own ComfyUI and models: the wizard closes, Preferences ›
Generative AI › Engine opens (to connect that ComfyUI), and the app stops offering the setup.
The panel then takes local models as set up and lists them; a ComfyUI that doesn't answer is
said when a model is used. Nothing opens by itself at a start any more, not even to continue an
interrupted setup. File › Set Up Local AI… still opens the wizard, and unticking **I set up
local AI myself** on the Engine page brings the offers back (`integrations.ai.setupManual`).

| Step | Shows | Changes anything? |
|---|---|---|
| 1. Your PC | Windows version, graphics card and its memory, driver, free space, an existing ComfyUI, whether the download servers answer | No |
| 2. Location | The engine folder (default `%LOCALAPPDATA%\LayerShop\engine`) and the models folder (default beside it; any drive), with the room needed against the room free; **Models you already have** (see below) | No |
| 3. Models | Light / Starter / Recommended / Everything (Light, MOSS Image alone, on a card under 16 GB, its model listed first and "suggested for your card"), and a checklist: size, what each is for, its licence and whether that allows commercial work, a gated model's two steps (Sign in with Hugging Face, Accept the licence), "not tested on cards this size" | No |
| 4. Install | One row per file with its progress; overall size, speed and time left; Pause | Yes |
| 5. Ready | The test image, how long it took, how many models the panel lists | Starts the engine |

- **No graphics card the engine can use** (a virtual machine's display adapter, Windows' basic
  one, or none) stops step 1: the card row says local models can't run here and points to cloud
  models, and Next stays off. Ticking **Install anyway, to run on the processor** under that row
  installs the engine anyway and starts it with ComfyUI's `--cpu` (also in the settings it
  leaves); the last step then only checks that the engine starts, with no test image, as these
  models take an hour or more per image on a processor if they fit in memory at all. For trying
  the setup out in a VM. (`ai.setup.probe` says `gpuUsable`; `ai.setup.plan`/`install` take
  `cpu`.)
- **When the engine dies while starting**, the error gives Windows' exit code in words (access
  violation, an instruction the processor lacks, a missing DLL), Python's crash-dump line and the
  call it crashed in (not the dump's last, outermost lines), and where its whole output is
  (`%APPDATA%\Photocraft\comfyui.log`).
- **The engine's step says what the engine is doing**, read from what it prints
  (`aigen::activity`): "Starting ComfyUI: loading PyTorch · 3:12", then for the test image
  "Generating with …: loading QwenImage into memory", "step 7 of 20, about 03:50 left", with a
  clock that keeps moving. **What's happening?** beside it opens the engine's own last 40 lines,
  live, and where all of it is (`ai.setup.status` › `engine`). A start that hangs ends after 10
  minutes of real time (a processor-only VM can take minutes to load PyTorch).
- **It carries on with the window closed.** Close (or the window's ×) while it runs asks
  **Keep Downloading** (the window closes, the setup goes on) or **Stop Download** (it pauses;
  what arrived is kept). The status bar shows how far it is, and clicking it (the bar or its
  words) brings the wizard back on the Install step; so does the line under Generate.
- **It can be stopped at any point**, by Pause, by closing the app or by a crash. What arrived is
  kept: files are downloaded to `<name>.part` and continued from where they stopped; the next
  launch offers **Continue Setup**. There is no separate resume code: a setup is always "plan
  what is missing, then run the plan", so resuming, adding a model later and repairing are the
  same thing.
- **Every file is checked against a pinned sha256** before it takes its final name. A file that
  arrives wrong is fetched once more, then refused with both checksums in the message.
- **Shared files are downloaded once** (Ideogram 4 uses Qwen Image 2.1's text encoder), and the
  totals count them once: Light 13.0 GB, Starter 18.5 GB, Recommended 44.1 GB, Everything
  271.9 GB. FIBO 2 Dev (13.6 GB alone, 8.4 GB beside FLUX.3 Klein), MiniMax H3 Image
  (49.3 GB, sharing no file) and SenseNova U1.6 (18.4 GB, sharing no file) are offered
  unticked: only Everything has them.
- **FLUX.2 Klein 4B** is optional. Tick it on the Models step to install the
  [four-step FP8 model](https://huggingface.co/black-forest-labs/FLUX.2-klein-4b-fp8)
  for generation, editing and masked fill. It needs no sign-in. The download is 12.45 GB
  from scratch or 4.07 GB if you already have Z-Image Turbo's Qwen 3 4B text encoder
  and FLUX.3 Klein's full FLUX.2 VAE. If an earlier scan paired it with Klein 9B's
  Qwen 3 8B encoder, run **Manage Models › Scan Server** again to correct the pairing.
- **A small card starts on Light.** With less than 16 GB of video memory
  (`photocraft_aisetup::manifest::LIGHT_BELOW_VRAM_GB`), the Models step starts on the Light
  preset, MOSS Image (13.0 GB, Apache 2.0, ungated), and lists it first; larger cards and
  unknown ones start on Recommended. A selection the user has already changed is kept when the
  probe answers. `ai.setup.manifest` says `suggested` (`light` | `recommended`) and orders
  `models` to match. "Not tested on cards this size" still shows: MOSS Image has only been run
  on a 24 GB card.
- **Gated models** (FLUX.3 Klein: Black Forest Labs' FLUX Kommunity License) can be
  downloaded only by someone signed in to Hugging Face who accepted the licence on the model's
  page. Its row only says where it stands (**Needs a Hugging Face sign-in (below)**, **Licence
  to accept (below)**, **Ready to download**, **Not available in this version**); what to do is
  in one place, the Hugging Face panel under the list, which stays in view however far the list
  is scrolled: **Sign In with Hugging Face** → **Next: accept the licence of …** with **Accept
  the Licence** (opens the model's page; **Check again**, and coming back to the app checks by
  itself) → signed in, nothing left to do. Install with it ticked and not ready asks first
  (**Install**, **Install Without FLUX.3 Klein**, **Cancel**): it is never silently left out.
  (Until 2026-10-24 the sign-in was a link in the model's row as well as the panel: two places,
  and the row had to be scrolled to.)
  - **Sign in with Hugging Face** is OAuth 2 with PKCE as a public app (no client secret):
    the browser opens Hugging Face's page and comes back to a one-shot listener on
    `127.0.0.1:<any free port>`; a `state` that is not the one sent is refused, and it gives up
    after five minutes (or Cancel). Scopes `openid profile gated-repos`: who the user is, and the
    public gated repos they were granted, nothing private. The access token lasts hours and is
    renewed with the refresh token before it expires (the access check just before Install
    renews it; gated files are downloaded first, while it is fresh). The app's client id is
    `photocraft_aisetup::hf::CLIENT_ID` (`LAYERSHOP_HF_CLIENT_ID` overrides it to try an app);
    empty, Sign in is unavailable and the token is the way in.
  - Where a model stands is one `HEAD` of its gated file with the token: 2xx (or the redirect
    to the CDN) ready, 401 not signed in (Hugging Face answers a token it doesn't take the same
    way, `X-Error-Code: GatedRepo`), 403 signed in without the licence, 404 **unavailable**: the
    maker renamed the file, and only a newer manifest knows where it went (signed out, Hugging
    Face answers 401 before it looks for the file, so this shows only to someone signed in; BFL
    renamed FLUX.3 Klein's files on 2026-10-17 and that is how it showed). Nothing is downloaded.
  - A sign-in Hugging Face no longer takes is not shown as signed in: one that ran out with no
    refresh token to renew it (`Credentials::expired`; `hfStatus` says `expired`), or one a
    `HEAD` answers 401 (it expired, or the app was revoked in Connected apps), is forgotten by
    the access check, and the panel says why above **Sign In with Hugging Face**. The app's
    access tokens last as long as its Hugging Face settings say (30 days at most).
  - **Use an access token instead** (collapsed) is the fallback, for organisation token
    policies or a sign-in that fails: a read token, checked with `/api/whoami-v2`. A token
    already on this PC (`HF_TOKEN`, or `huggingface_hub`'s token file) is offered as **Use the
    sign-in found on this PC**, and used only on that click. Signed in with Hugging Face, the
    token fallback is hidden.
  - The sign-in (access and refresh token, expiry, username) is kept in `ai-keys.json` with the
    API keys: never in the preferences, never in what a command returns or `ui.inspect`
    reports, never logged. Every request with a token goes to `https://huggingface.co/` only;
    the downloads drop it on the CDN redirect. **Sign out** forgets it here; **Connected apps**
    links to Hugging Face's settings, where the app is revoked. **How does this work?** links to
    <https://layershop.aardvarkstudios.net/hugging-face/>.
- **The engine** is ComfyUI's official Windows portable build, pinned by version and sha256
  (0.48.0 today, since 2026-12-10 for Ideogram 4.6; 0.46.0 before, for SenseNova U1.6; 0.45.0 before that, for MiniMax H3 Image; 0.43.0 before that, for FIBO 2; 0.42.1 before that, for MOSS Image; NVIDIA, NVIDIA with CUDA 12.6 for older cards and drivers, AMD and Intel
  builds, the last two untested). It is unpacked in pure Rust; the archive is refused whole if
  any entry would land outside the engine folder. It gets a port of its own (8190 or the next
  free one), so it never collides with a ComfyUI on 8188 or ComfyUI Desktop on 8000, and it is
  started hidden when a local model needs it and stopped when the app quits.
- **Use my ComfyUI** installs nothing: it connects to the ComfyUI at an address, reads how it
  was started when it runs on this computer, scans its model files, and offers to download only
  the recommended files it lacks into its models folder. When the first screen finds a ComfyUI
  (running, or installed by ComfyUI Desktop), it asks with two big buttons in place of Next:
  **Continue with My ComfyUI** or **Continue with New ComfyUI** (recommended); without one, Use
  my ComfyUI is a link in the footer. Its screen has **Install New ComfyUI Instead** to change
  one's mind.
- **An older ComfyUI of one's own is told what won't run.** Each model of the setup names the
  first ComfyUI release that runs it (`minComfy` in `crates/aisetup/manifest.json`, read from
  ComfyUI's release tags: the newest of its architecture, its nodes and its weight format):
  FLUX.2 Klein 4B 0.9.2, Ernie 0.19.0, HiDream O1 0.21.1, Ideogram 4 0.24.0, Z-Image Turbo and Krea 2 0.27.0 (int8
  weights), Qwen Image 2.1 0.37.0, Ming Image 0.38.0, FLUX.3 Klein 0.41.0, MOSS Image 0.42.0,
  FIBO 2 0.43.0, MiniMax H3 Image 0.45.0, SenseNova U1.6 0.46.0, Ideogram 4.6 0.48.0. None may be later than the pinned engine (the manifest is refused otherwise).
  The version is what the ComfyUI says when Connect reaches it (`ai.comfyModels` › `version`),
  else, before that, what the first look found (the running one's `/system_stats`, or the
  installed ComfyUI Desktop's `comfyui_version.py`; the first screen's row reads "ComfyUI 0.41.0
  detected"). When it is older than the pinned engine, the Your ComfyUI screen says so under
  the address, names the offered models it can't run with the version each needs, and says
  other features may not work, to update ComfyUI or install a new one instead; the Models page
  says "needs ComfyUI 0.48.0 (yours is 0.41.0)" beside each such model. They can still be
  ticked: ComfyUI can be updated later. A version that can't be read claims nothing.
- **Its models folder is filled in.** The folders a ComfyUI reads models from come from the
  ComfyUI itself when it runs (`GET /experiment/models`), else from how it is started: its base
  folder or `--models-directory`, and the extra model paths files it reads (ComfyUI Desktop
  passes one listing its shared models folder). The first, where ComfyUI saves new models
  itself, is suggested; the others are a click away, and a folder it doesn't read is warned
  about. With none found, the screen says where the folder usually is.
- **Cloud models only** closes the wizard and opens the API Keys page.
- **Remove Local AI…** deletes the engine, and if asked the model files the setup lists, and
  says how much room that freed. Only what the setup installed is touched: files you put in the
  models folder yourself stay, and a ComfyUI you set up yourself is never removed.
- **Uninstalling the app** (the MSI) asks what goes with it: the engine (ComfyUI with its own
  Python; no Python of the system's is ever installed), the models the setup downloaded (both
  ticked), and the settings, presets, API keys and Hugging Face sign-in (not ticked), each with
  its size. Model files in a folder the user chose go only where the setup put them; models
  downloaded into the user's own ComfyUI are never touched. An upgrade asks nothing and keeps
  everything; so does a silent uninstall unless `REMOVEDATA=ai|all`. The code:
  `apps/photocraft/src/uninstall.rs` (`photocraft.exe --uninstall-cleanup`), run by the MSI.

What can go wrong is said where it happens: a drive without the room (found before anything is
downloaded, with the drive and the amount), a folder path too long for Windows, a network that
stays down (the setup pauses; Continue picks up), a gated file (skipped, the rest carries on),
an antivirus holding a file, an engine that does not start (the last lines of `comfyui.log`), a
test image that runs out of memory (not a failed install: a smaller model is suggested).

The setup's own record (what was chosen, how far it got) is `ai-setup.json` in the settings
folder: a file of its own, not a preference.

**A portable copy can be moved**, to another folder, drive or computer: the engine and the models
in its `LayerShopData` go with it, and the next launch points the record, the engine's list of
models folders and the launch settings at the new place (`ai_setup_cmds::follow_moved_folder`).
An engine or models folder chosen elsewhere is not looked for: choose it again.

### Models you already have

Someone who has used ComfyUI before has a models folder full of models and LoRAs. Downloading
them again into the engine's folder would be a waste, and pointing the engine's own models
folder at theirs would make the setup's downloads and deletions land in it. So the engine this
app installs can read **models folders of the user's own** beside its own (up to 16):

- **Where:** the wizard's Location page (**Models you already have › Add Folder…**), and
  **Preferences › Generative AI › Model Folders** once the engine is installed (**Add
  Folder…**, and the bin on a folder's row). Agents read them with `ai.setup.modelFolders
  {list: true}` and open one with `ai.setup.openModelFolder`. Picking a ComfyUI folder picks the `models` folder in
  it; a folder with none of the model folders in it (`checkpoints`, `diffusion_models`, `loras`,
  …) is refused with why.
- **Only read:** nothing is ever written into them or deleted from them. Downloads still go to
  the setup's own models folder, which ComfyUI searches first (`is_default`). **Delete files…** is
  not offered for a model whose files are there: the Models page says **in your folder**.
- **Not downloaded again:** a file a setup needs that one of them has, under its folder or the
  older name ComfyUI still reads (`unet` for `diffusion_models`, `clip` for `text_encoders`),
  with the manifest's size, counts as there. The Install row says **in your models folder**.
- **The engine reads them** through its `layershop-models.yaml`: one `yoursN` section per folder,
  with the older folder names, written by every setup and whenever the folders change (in each
  engine folder the setup installed). ComfyUI reads that file when it starts, so a change stops
  the engine this app started; it starts again the next time a model needs it.
- **The model list follows:** what their files make runnable is added and ticked, as **Scan
  Server** does, and what went with a removed folder is unticked. The Preferences page scans its
  own copy of the settings (so OK keeps it), which starts the engine on the new folders. Their
  LoRAs show in each model's LoRA list once scanned.
- Files in subfolders are listed as ComfyUI lists them (`styles\pixel_art.safetensors`), and only
  the file types it loads (`.gguf` needs a custom node the engine doesn't have, so it is left
  out).
- **Not for "Use my ComfyUI":** that ComfyUI reads the folders its own `extra_model_paths.yaml`
  names; adding one there is the way.

## Starting ComfyUI for you

On the **Engine** page, switch on **Start ComfyUI when a local model needs it and it isn't
running**. Then you don't open ComfyUI yourself: the first local generation starts it hidden
(the panel shows "Starting ComfyUI…", typically half a minute), later ones reuse it, and it is
stopped when PhotoCraft quits.

Under it, **Also start it when PhotoCraft starts, so it is ready sooner** starts ComfyUI in the
background as soon as the window is up, with "Start ComfyUI" and a progress bar in the status bar
(Cancel stops it), so the first local generation doesn't wait for it. The status bar says
"ComfyUI is ready" when it answers; a start that fails is reported like any other job. It needs
the box above, launch settings on this computer, and does nothing when a ComfyUI already answers.

- **A ComfyUI that is already running is used as it is.** PhotoCraft first asks the address; if a
  ComfyUI answers (ComfyUI Desktop, a terminal), nothing is started, and nothing is stopped later:
  it is yours. Only a server PhotoCraft started is ever stopped (on quit, or with **Stop Server**).
- **Find Installation** fills in the Python, folder and arguments: from the ComfyUI that is
  running now (exactly how it was started), or, when none is running, from the engine the setup
  installed, or else the installation ComfyUI Desktop recorded on this computer. The port comes
  from the address.
- **Browse…** is for any other installation (a git clone, the portable build): choose its
  `main.py` and its `python.exe`. Whichever half sits in a usual place next to the other
  (`.venv`, `venv`, `python_embeded`) is filled in for you, also in place of one that isn't there
  any more. Outside Windows the Python path is
  typed, as it has no file type to browse by.
- What these buttons did is reported right under them.
- Its output goes to `comfyui.log` in the settings folder; a start that fails quotes its last lines.
- If PhotoCraft crashes, a server it started keeps running. The next launch finds it answering
  and uses it, but no longer stops it on quit: close it from the Task Manager, or just leave it.
- If you open ComfyUI Desktop while PhotoCraft's server holds the port, Desktop has to pick
  another port or wait. Stop PhotoCraft's with **Stop Server** first.
- Agents (MCP / control channel) cannot change the launch settings: they name a program to run.
  For the same reason they cannot run the setup wizard's installing commands.

## The recommended models

A new installation lists the models in `Model::defaults()` in `crates/aigen/src/model.rs`.
The original comparison on 2026-10-13 used one prompt (a coffee-shop scene with two people)
rendered at 1920 x 1080. The list also includes models added since that comparison.

They are in the **recommended order**, best and newest first, which is the order of the AI Gen
panel's model list; the first is the one `ai.generate` uses when no model is named. Cloud
models come before local ones, in the order of [Artificial Analysis' text-to-image
board](https://artificialanalysis.ai/image/leaderboard/text-to-image) on 2026-10-13; the local
ones follow as that comparison left them (our own judgement: the board ranks one of them).
`Model::rank()` holds the order, also for models that are not listed by default, and
**Recommended Order** applies it to a list that has drifted.

| Model | Runs | Settings |
|---|---|---|
| GPT Image 2.6 Sunburst | OpenAI | quality auto, 1 MP |
| GPT Image 2.6 Flare | OpenAI | quality auto, 1 MP |
| Grok Imagine Image 2.0 | xAI | quality auto, 1K |
| Nano Banana 2 (`gemini-3.1-flash-image-preview`) | Google Gemini | 1K |
| FLUX 3 Image | Black Forest Labs | 1K |
| Muse Image 2 | Meta | 2 MP |
| Nano Banana Pro (`gemini-3-pro-image-preview`) | Google Gemini | 1K |
| Qwen Image 2.1 | local | 25 steps, CFG 1, 1 MP |
| Krea 2 Turbo | local | 8 steps, CFG 1, 1 MP |
| Z-Image Turbo | local | 8 steps, CFG 2, `res_multistep`, shift 3, 1 MP |
| FLUX.3 Klein | local | 50 steps, CFG 3.5, 1 MP |
| MOSS Image | local | 25 steps, CFG 2.5, `er_sde`, the selection's own size |
| FIBO 2 Dev | local | 50 steps, CFG 5, structured negative, 1 MP |
| MiniMax H3 Image | local | 6 steps, CFG 1, 4 MP |
| SenseNova U1.6 | local | Turbo LoRA, 8 steps, CFG 1, 4 MP |
| FLUX.2 Klein 4B | local | distilled FP8, 4 steps, CFG 1, 1 MP |
| Ideogram 4 | local | 28 steps, CFG 5, shift 5, 1 MP |
| HiDream O1 | local | 40 steps, CFG 5, `dpmpp_2m_sde_gpu`, noise scale 8, its trained sizes; prompt written by Gemma 4, result refined by Z-Image Turbo at 0.35 |
| Ernie Image Turbo | local | 8 steps, CFG 1, 2 MP |
| Ming Image 0.2 Design | local | 12 steps, CFG 1, 2 MP |

**In the panel** the model list is in two sections, headed **Cloud API** and **Local Models**;
the names are the models' own, and so is the tag in the name of the layer a generation lands on.

**Only models that can run are offered.** A ticked model is in the panel's list when it can run
now: a cloud model once its provider's API key is there; a local one once local AI is ready (set
up by the wizard or the Engine page, or a ComfyUI has answered) and, when the server has
said which files it has, its file is among them. The panel asks the ComfyUI in the settings for
its files, without starting it (`ai.comfyModels` with `start: false`), when it is first shown,
after a Local AI setup ends, and when the app gets the focus back (at most once a minute); a
server that isn't running is not reported as an error, and what it said last stays. While a
setup runs, local models wait: the panel says "Local AI is being set up", with its progress and
**Show Progress**, and cloud models with a key still work. With nothing that can run it says why
and offers **Set Up Local AI…** and **Add an API Key…** (or **Manage Models…**), then **Run
Setup Wizard Again…**, which opens the wizard on its first screen with the last setup's route and
models forgotten (its folders are kept). `ai.generate`
and `ai.models` are unchanged: an agent can still name any model.

**Leaving a kind out.** Switch off **Cloud models** or **Local models** at the top of Manage Models
and the panel's model lists (Create and Edit) no longer offer that kind; the models stay set up.
`integrations.ai.showCloud` / `showLocal` are the settings. A model of a kind that is left out
still runs when `ai.generate` names it.

Two of these differ from ComfyUI's templates: Z-Image Turbo's CFG is 2 (the template's is 1) and
Ideogram 4's is 5 (the template's is 7). The architecture presets and **Scan Server** use the
same values, so a model added either way gets them.

The local entries name the files that comparison ran (`z_image_turbo_int8_convrot`,
`krea2_turbo_int8_convrot`, …). A server often has the same model stored another way (`bf16`,
`fp8_scaled`): **Scan Server** then points the listed entry at the server's file and keeps its
settings, instead of listing the model twice ("1 matched to the server's files"). Until then
the list marks the entry *File not on the server*.

Preferences saved before have their own model list and keep it; **Restore Defaults** adds the
recommended models such a list is missing.

## Local models

ComfyUI must be running, or set up to be started (above). The portable build listens on port
8188, ComfyUI Desktop on 8000. Each
model has an **architecture**, which decides the workflow PhotoCraft queues, and the files it
loads. The workflows follow ComfyUI's own text-to-image templates and use only built-in nodes:

| Architecture | Loads | Sampling |
|---|---|---|
| Z-Image | diffusion model, text encoder (`lumina2`), VAE | AuraFlow shift, KSampler |
| Krea 2 | diffusion model, text encoder (`krea2`), VAE | KSampler |
| FLUX.2 (Klein, Dev) | diffusion model, text encoder (`flux2`), VAE | Flux2Scheduler, CFG guider, optional FLUX guidance |
| FLUX.1 | diffusion model, two text encoders, VAE | FLUX guidance, KSampler |
| Ernie Image | diffusion model, text encoder (`flux2`), VAE | KSampler |
| HiDream O1 | one checkpoint | noise scale, patch seam smoothing, KSampler; edges in multiples of 32; see below |
| HiDream I1 | diffusion model, four text encoders, VAE | SD3 shift, KSampler |
| Ideogram 4 | diffusion model + unconditional model, text encoder (`ideogram4`), VAE | AuraFlow shift, dual-model guider |
| Ideogram 4.6 | diffusion model, text encoder (`ideogram4`), FLUX.2's VAE; ComfyUI 0.48 or later | Ideogram 4 scheduler with 4.6's values, a guider without CFG, 12 steps; edits through Reference Multi Latent and Snapback; see below |
| Qwen Image | diffusion model, text encoder (`qwen_image`, Qwen 2.5 VL), VAE | AuraFlow shift, KSampler |
| Qwen Image 2.1 | diffusion model, text encoder (`qwen_image`, Qwen 3 VL 8B), the 2.1 VAE | its own prompt node, KSampler; edges in multiples of 32 |
| Ming Image (0.2 Design) | diffusion model, text encoder (`qwen_image`, Ling mini 2.0), its own VAE | FLUX shift by size, a guider without CFG, 12 steps; see below |
| MOSS Image (SFT, Base) | diffusion model, text encoder (`moss_image`, Qwen 3.5 9B), the small FLUX.2 VAE | skip layer guidance (layer 22), KSampler; a layout prompt; see below |
| FIBO 2 (Dev, Edit Turbo) | diffusion model, text encoder (`fibo2`, Qwen 3 VL 4B), the FLUX.2 VAE | its own prompt node, KSampler; see below |
| MiniMax H3 Image | diffusion model, text encoder (`minimax`, Qwen 3 VL 32B), its own VAE | its own conditioning node, KSampler; edges in multiples of 32; see below |
| SenseNova U1.6 | one checkpoint, its 8-step LoRA | KSampler (Turbo: 8 steps, CFG 1); edits through its own conditioning node; edges in multiples of 32; see below |
| FLUX.1 Fill (inpainting only) | diffusion model, two text encoders, VAE | Inpaint Model Conditioning, FLUX guidance, KSampler |
| Qwen Image + InstantX ControlNet (inpainting only) | diffusion model, text encoder (`qwen_image`), VAE, ControlNet | ControlNet Inpainting Apply, AuraFlow shift, KSampler |
| Checkpoint (SD / SDXL) | one checkpoint | KSampler |
| Custom workflow | whatever your workflow loads | yours |

Per model: steps, CFG, sampler, scheduler, shift, FLUX guidance, seed (-1: random each time),
negative prompt (used when CFG is above 1), a speed LoRA, the LoRAs the panel may add, and the
render size. The **Speed LoRA** always applies: it is the few-step LoRA (Qwen's Lightning) that the
model's steps and CFG are set for, which Scan Server fills in when the server has it. The panel
doesn't show it. The **LoRAs** below it are the ones the panel offers ([LoRAs](#loras)).

**Ideogram 4 refuses some seeds.** On some seeds, for harmless prompts too, the model draws a
flat grey picture reading "Image blocked by safety filter" in place of the image. The words are
drawn by the weights: the graph has no filter node, and ComfyUI and PhotoCraft have none. The same
prompt on another seed gives a normal image (seen 2026-10-12: one seed refused, the next did not).
PhotoCraft recognises the picture (mid-grey, about 96–98% of the pixels flat, a little light type,
no colour; real images are at most 20% flat), never puts it on a layer, and renders again on a
new random seed, up to three more times, saying so in the progress line. If every seed is refused,
or the seed was fixed in the model's settings or the `seed` parameter, `ai.generate` fails with an
error that says so and the document is untouched. Rewording the prompt is the only other remedy.

**Ideogram 4.6** (dev) runs on ComfyUI's own nodes for it, which came with ComfyUI 0.48.0
(2026-12-09); File › Set Up Local AI installs that engine. Its files are Ideogram's own ComfyUI
release (`ideogram-ai/Ideogram-4.6-dev-Comfy`, gated: accept its licence on that page first,
then sign in to Hugging Face in the setup): the diffusion model
(`ideogram_4.6_int8_convrot.safetensors`, 9.6 GB; a bf16 file is there too), Ideogram 4's text
encoder (Qwen 3 VL 8B) and FLUX.2's full VAE. ComfyUI applies 4.6's latent statistics itself, so
a VAE with them built in (which LayerShop used before 0.48) decodes its pictures washed out:
Scan Server picks FLUX.2's VAE. Its licence is Ideogram 4.6 Non-Commercial. Scan Server
recognises a file named `ideogram_4.6…`, `ideogram4.6…`, `ideogram-4.6…` or `ideogram46…` as
this model, and any other `ideogram` file as Ideogram 4; earlier 4.6 files (Ideogram 4's layout,
or a community converter's) load on 0.48 as well. The setup offers it unticked (only Everything
has it): 20.5 GB alone, 9.6 GB beside Qwen Image 2.1 and FLUX.3 Klein, whose text encoder and VAE
it shares.

- It runs without guidance, so there is no unconditional model and no negative prompt: 12 steps
  at CFG 1, on ComfyUI's Ideogram 4 scheduler with the values of Ideogram's own preset for 4.6
  (mean 1.25, spread 2.25, and the size moving the mean by a quarter of the log of the pixel
  count over 512²).
- It reads Ideogram 4's structured captions, so Regions work as they do with Ideogram 4. Asked
  for a transparent background, it paints a checkerboard; use **Remove Background** after it.
- **Editing** encodes the instruction as Ideogram 4's (`CLIPTextEncode`) and hands it to
  `ReferenceMultiLatent` with the VAE and the pictures, at their own size: the one edited as
  `image0`, then up to four references. Its empty latent is what is sampled, so the result is
  the edited picture's size; edits are worked on at 4 megapixels at most, on a grid of 32
  pixels. Sampling is as for creating.
- Without a selection, `Ideogram46Snapback` puts back every pixel the edit left alone (change
  threshold 15, blur 8, feather 60, shade matching, as in ComfyUI's template). With a selection
  the edit paints inside it alone (Set Latent Noise Mask), as with every edit model, and
  Snapback is not used.
- Settings saved by LayerShop 0.24.4 Preview 1 named files that can't be downloaded: an
  unpublished repack (`ideogram4.6_dev_fp8_scaled`) and a VAE with 4.6's statistics built in
  (`ideogram4.6_vae`, washed out on ComfyUI 0.48). An Ideogram 4.6 model with either loads
  with the published file in its place (`ideogram_4.6_int8_convrot`, `flux2-vae`), so its
  settings offer **Install…** instead of asking for a manual download
  (`aigen::model::migrate_saved`, applied with the rest of the saved `integrations`). Other
  file names are left as the user chose them.
- Before any 4.6 job PhotoCraft asks the server for `Ideogram46MagicPrompt`
  (`GET /object_info/…`), a node only ComfyUI 0.48 and later have. On an older server the job is
  refused in words, saying to update the engine, before anything is sent.
- **Magic Prompt** (creating and editing). Ideogram's Magic Prompt LoRA,
  `qwen3vl_8b_ideogram_4.6_magic_prompt_lora_bf16` in `models/loras` (ideogram-ai/Ideogram-4.6-dev-Comfy,
  gated, 840 MB), rewrites the prompt as the detailed caption the model was trained on.
  - **Installing and choosing it** is the model's settings: the *Magic Prompt LoRA* row of its
    Files. Without the file it shows **Install**, which downloads it with the Local AI setup's
    downloader (`ai.magicPromptInstall`, pinned with its checksum; the setup's Hugging Face
    sign-in is sent, and Ideogram's licence must be accepted on Hugging Face with that account)
    and names it in every Ideogram 4.6 model that names none. With the file the row picks among
    the Magic Prompt LoRAs only; *(none)* turns the feature off for that model. Manage
    Models › Scan Server also names it when the file is on the server. The model's `enhancer`
    holds it.
  - **Using it** is the AI Gen panel's **Magic Prompt** box in Advanced, shown for Ideogram 4.6
    when creating or editing, ticked unless the user unticks it (the panel remembers it). Until
    the settings name the LoRA the box is off with **Set Up…** beside it, which opens them.
    The panel sends `ai.generate {"magicPrompt": bool}`; `false` sends the prompt as typed
    (for exact wording and colour codes). A prompt Enhance wrote is not expanded again.
  - **In the workflow**, as in ComfyUI's two 4.6 templates: a Load LoRA node puts it on the text
    encoder alone (model strength 0, text encoder strength 1), `Ideogram46MagicPrompt` rewrites
    the prompt with that encoder as the JSON caption the model was trained on (seed the
    picture's, at most 8192 tokens, temperature 0.7, top k 20, top p 0.8), and the caption is
    encoded by the text encoder without the LoRA. Creating, it is given the size asked for (it
    frames the caption for its shape); editing, the pictures in the order `ReferenceMultiLatent`
    gets them, the one edited first, which it reads. A prompt that is already a JSON caption
    (Regions, or typed) goes in as typed, as does a repaint or a restyle from the Create tab,
    which the templates don't cover. The prompt you typed is what the layer records. The panel
    shows "Rewriting the prompt…" while it runs.
- On 2026-12-11 (ComfyUI 0.48, RTX 4090, seed 42), "poster for a jazz night called Blue Hour"
  without the writer gave a crowded poster with garbled small print. With it the poster was
  clean and well set, with readable lines the writer added on its own (a date, a venue, a
  price). The writer took 21 s the first time and is cached while the prompt and seed stay.
- Given the Magic Prompt LoRA as an ordinary LoRA (the panel's LoRAs, a model's LoRA list or
  Speed LoRA), a job is refused in words, naming the file and where it belongs: on the image
  model it would change nothing. The model settings mark it in a LoRA list too.

**HiDream O1** follows ComfyUI's two HiDream O1 templates (2026-10-12):

- **The full model** (`hidream_o1_image_bf16`, `…_mxfp8`): 40 steps, CFG 5, `dpmpp_2m_sde_gpu`,
  the `normal` scheduler, noise scale 8, and Patch Seam Smoothing over the last fifth of the
  schedule (the model works on pixels in patches, whose edges can show).
- **Dev** (a checkpoint with `dev` in its name, distilled): 28 steps, CFG 1 (no negative
  prompt), noise scale 7.6, the LCM sampler with its noise clipped at 2.5, and no smoothing.
  Choosing another sampler for it samples it as the full model is.
- **It renders at the sizes it was trained at**, about four megapixels each: 2048 × 2048,
  2304 × 1728, 2560 × 1440, 2496 × 1664, 3104 × 1312, 2304 × 1792 and their upright forms. A
  text-to-image gets the one closest to the selection's shape, whatever **Render size (MP)**
  says, and the result is cropped to the selection. Away from those sizes the model fails: at
  one and two megapixels (1344 × 736, 1824 × 1088) a photographic scene came out smeared and
  waxy, where the same prompt at 2560 × 1440 was sharp (2026-10-12). A render size of 0 still
  renders at the selection's own size. A picture it is given (a fill, a restyle) is worked on
  at the render size in megapixels, 4.2 unasked.

- **Prompt writer** (text to image; its settings' *Prompt writer*, a Gemma 4 text encoder such
  as `gemma4_e4b_it_fp8_scaled`). The model was trained on one descriptive paragraph per
  picture. Given a list of instructions ("Create…", "The man should…", "Avoid: …") it drew
  posed people with waxy skin; given the same request as a description, candid ones with real
  skin. With a writer set, ComfyUI's Generate Text node rewrites the prompt that way before the
  picture is rendered (same seed, same rewriting); the prompt you typed is what the layer
  records. Without one the prompt goes in as typed.
- **Refining pass** (text to image; *Refine with*, Z-Image Turbo with its text encoder
  `qwen_3_4b` and VAE `ae`). The decoded picture is gone over once by Z-Image Turbo (8 steps,
  CFG 1, `res_multistep`) at **Refine strength** 0.35, which adds the fine texture of skin,
  stubble and fabric and keeps the picture. Leave *Refine with* empty for none.
- **Scan Server** sets both when the server has the files. With both, the coffee-shop scene
  took about 150 s on an RTX 4090 against 60 s without (three models are loaded in turn); raise
  the timeout in Preferences › Generative AI if yours is lower. Neither is used when the model
  is given a picture.

**Ming Image** (0.2 Design, from inclusionAI) is made for layouts with text: pages, posters,
UI screens, logos. Put the copy you want rendered in quotes. It follows ComfyUI's two Ming
templates, and differs from the other models in four ways:

- **It renders at 2 megapixels** unasked (1408 × 1408 for a square), as ComfyUI's template
  does. At one megapixel it is faster but small type is garbled. At four (2672 × 1504 for 16:9) a
  photographic scene came out waxy and gained a third person the prompt did not ask for, where
  the same seed at two megapixels matched the template's result (2026-10-12). Change **Render
  size (MP)** in its settings.
- **A picture it is given is worked on at 2 megapixels at most** (a change, a restyle, a fill),
  whatever the render size is raised to. The picture doubles what the model attends to: an edit at 4 MP took 45 s against 17 s at 2 MP,
  and one stalled for ten minutes while ComfyUI encoded the picture beside the 18 GB text
  encoder on a 24 GB card. A render size of 0 (the selection's own size) is not capped.
- **Alpha Channel** is on for it, on Create. PhotoCraft puts the model's own phrase for it
  (`RGBA, 4-channel, transparent background`) in front of the prompt, unless the prompt already
  starts with one of the phrases its authors list. It is not dependable: the background came
  out transparent in 14 of 20 tries above one megapixel and in 1 of 7 at 1024 × 1024, depending
  on the prompt and the seed, and otherwise it is opaque white. Generate again when it is. With
  the box off the result is always opaque. An edit comes back opaque whatever it is asked.
- **Sampler** in its settings is for text to image (euler). Given a picture it is sampled with
  the LCM sampler of the edit template (noise 1.02): with euler an edit, a restyle and a fill at
  less than full strength came out speckled. CFG 1 uses no negative prompt, as the templates
  do; above 1 the negative prompt is used.

Not run: the templates' prompt enhancer (Qwen 3.8 27B rewriting the prompt into a layout
caption; write the layout out yourself, section by section, or use a custom workflow) and their
*comfy kitchen attention* node (not available on every GPU; 13 s against 14 s at 2048 × 2048).
Ming Image Design Layer, which takes a design apart into layers, is a different model and is
not detected.

Tried against ComfyUI 0.39 (RTX 4090, models loaded): text to image in 3 s at 1024 × 1024 and
14 s at 2048 × 2048; an edit that recolours two buttons and replaces a headline in 17 s, with
the rest of the page unchanged; a restyle at 60% in 22 s. Ticked **Supports inpainting**, it
replaced a cup with a teapot inside a selection, in the scene's light, at 80% and 100% strength
(two tries, one picture). These figures, and the transparency counts above, are from 0.1 Design.
0.2 Design (November 2026) has the same architecture, configuration and VAE, so it is driven the
same way; inclusionAI's own code shows it only for text to image, and its edits and transparent
backgrounds have not been tried here yet. A 0.1 Design file already on the server is still found
by Scan Server and runs as before.

**MOSS Image** (from OpenMOSS, Apache 2.0) renders text to image from a *layout prompt*: JSON
that describes the whole picture and places what it describes in boxes on the canvas. That suits
a selection: what you ask for is drawn to fill it. It follows ComfyUI's MOSS Image templates
(25 steps, CFG 2.5, `er_sde`, the authors' negative prompt, skip layer guidance on layer 22 over
the first half of the schedule), and differs from the other models in three ways:

- **It renders at the selection's own size** (the whole canvas without one), in multiples of
  16, so the result is not scaled to fit. Its authors give 0.25 to 4 megapixels as the range it
  renders well: a smaller or larger selection is rendered at the nearest end of it, in its
  shape, and scaled. A **Render size (MP)** above 0 in its settings renders at that size instead.
- **A typed prompt becomes a layout**: the prompt as the picture's caption, and one object with
  the same caption in a box 5% in from the canvas's edges. Without the box the subject sat small
  in the middle of a wide selection; with a box at the very edge it filled the selection but was
  cropped by it (a car without its wheels); at 5% it filled it whole (2026-10-18). A scene
  described this way still comes out as a scene.
- **A prompt that is a layout already goes as written**: a JSON object with `summary` or `items`,
  in the authors' format (see [MOSS Image](https://openmoss.ai/MOSS-Image/)):

  ```json
  {"summary": {"caption": "A minimalist travel poster, cream background, a blue mountain"},
   "items": [
     {"label": "text", "caption": "Large dark-blue uppercase title", "text": "EXPLORE", "bbox": [-416, -384, -288, 384]},
     {"label": "object", "caption": "A flat blue mountain illustration", "bbox": [-192, -288, 384, 288]}],
   "bbox_coord_space": "abs_centralized", "bbox_format": "yxyx"}
  ```

  Boxes are `[top, left, bottom, right]` in pixels of the selection (the canvas without one),
  measured from its centre: a 1024 × 1024 selection runs from -512 to 512 each way. Labels are
  `object`, `character` and `text` (with the words to render in `text`). When the render size
  differs from the selection's, the boxes are scaled with it.

It can't change a picture following an instruction or inpaint (the Edit tab doesn't offer it);
Restyle (image to image) gives it the prompt as typed. Not run: the templates' prompt upsampler (the same Qwen 3.5 9B
rewriting the prompt as a caption), which can rewrite a layout away.

MOSS Image came to ComfyUI on 2026-10-16, after its 0.41.0 release, so it needs a later
ComfyUI (ComfyUI Desktop has it); an older server rejects its text encoder type, and the error
says to update. The Local AI setup pins ComfyUI 0.48.0, which has it, and offers it (the Light
preset on a small card); Scan Server finds it on a ComfyUI that has its files (`moss_image_sft_…` or
`moss_image_base_…`, `qwen3.5_9b_w4a8_gptq…`, `flux2-vae_small…`).

**FIBO 2** (from Bria) generates and edits with the same weights, in FLUX.2's latent space,
with Qwen 3 VL 4B reading the prompt. It follows ComfyUI's FIBO 2 Edit templates:

- **Dev** (`fibo2_dev_…`, the full model): 50 steps, CFG 5, `euler` / `simple`, and the
  template's negative prompt, a structured caption of what to steer away from (plastic skin,
  blur, oversaturation).
- **Edit Turbo** (`fibo2_edit_turbo_…`, distilled from Dev, and despite its name a
  text-to-image model too): 4 steps, CFG 1, no negative prompt. Scan Server sets this up from
  the file name.
- **An edit is lined up with the picture pixel for pixel.** Its prompt node scales a single
  picture to the result's size; PhotoCraft asks for the picture's own size, so nothing is
  cropped. With references, each is taken at the size the model was trained at.
- **A picture it is given is worked on at one megapixel at most**, whatever the render size is
  raised to: it was trained there, and above it follows the instruction less (the template's
  notes). A render size of 0 is not capped.
- **Plain instructions work.** The model also reads Bria's structured captions (VGL, JSON), and
  a prompt that is one goes in as written.

Not run: the template's prompt enhancer (Qwen 3 VL 8B rewriting the instruction as a structured
caption, about 3000 tokens with Bria's long system prompt); an instruction as typed was
followed without it. Tried against ComfyUI 0.43.0 (RTX 4090, `fibo2_dev_int8_convrot`): asked
to add a red deer to the meadow picture FLUX.3 Klein failed on, it drew one well-formed stag
and kept the rest of the picture as it was, in 50 s (54 s with the models loading); a red wool
hat put on a rock in 50 s; text to image at 1216 × 832 in 24 s. With a selection it doesn't
know where the selection is, as no edit model does: "add a rowing boat in the grass" with the
bottom-right corner selected drew the boat mid-picture, outside the selection, so nothing
changed; "… in the bottom right of the picture" put it inside, with the rest untouched. In an
outpainting it is shown the whole area, empty margins included, not the picture alone as most
edit models are: it lines its result up with what it is shown, and the picture alone would be
stretched over the whole. It paints the margins all the same: the meadow shrunk to the middle
of a white canvas, margins selected, "extend the photo outwards" came back with sky, trees and
meadow all round and no seam, in 54 s (one seed).

FIBO 2 came to ComfyUI with its 0.43.0 release: an older server rejects its prompt node, and
the error says to update. The Local AI setup (pinned at 0.43.0 for it, 0.46.0 since) offers FIBO 2 Dev unticked (only
the Everything preset has it), from Comfy-Org's repack (`Comfy-Org/Fibo-2.0`, which ComfyUI's
template downloads): Bria's own repository holds only the diffusers weights, behind a form. Its
row says "non-commercial use only" and links Bria's page. The weights are licensed CC BY-NC 4.0
(non-commercial use unless you have an agreement with Bria). Scan Server finds it on a ComfyUI
that has its files (`fibo2_…`, `qwen3vl_4b_…`, `flux2-vae…`).

**MiniMax H3 Image** generates and edits with the same weights, in six steps without guidance.
It follows ComfyUI's MiniMax H3 Image templates (Text to Image, Image Edit):

- **Files** (`Comfy-Org/MiniMax-H3-Image`): the diffusion model
  `minimax_h3_image_pruned_int8_convrot` (21.0 GB; also `_w4a8`, 12.5 GB, and `_bf16`, 40.2 GB),
  the text encoder `qwen3vl_32b_minimax_h3_int8_convrot` (27.1 GB; `_nvfp4_awq`, 15.7 GB, is
  for the newest cards) and the VAE `minimax_h3_image_vae_fp16` (1.2 GB). Scan Server finds
  any of them, and treats the int8, 4-bit and bf16 diffusion models as one model.
- **Four megapixels.** The templates render at 4 MP and say the model works from about 4 to
  20 MP (best near 16) and does poorly below; edges are multiples of 32. A picture it edits is
  scaled to the render size, as the Image Edit template scales it to 4 MP.
- **Its own conditioning node** (*MiniMax H3 Image Conditioning*) reads the prompt with the
  pictures and gives the latent to sample; the negative side is zeroed, as in the templates.
- **Pictures are named `<Picture 1>`, `<Picture 2>`, …** to the model: the picture to edit is
  `<Picture 1>`, the references follow. A prompt's "image 2" (and a mention written out as
  `Luna (image 2)`) is sent as `<Picture 2>`. It takes fifteen references, sixteen pictures in
  all (its authors' card: "up to 16 reference images"); the other models take three.
- Not run: the templates' prompt writer (Qwen 3.5 9B with MiniMax's long system prompts,
  rewriting the prompt as a detailed caption); use the panel's Enhance instead.

MiniMax H3 Image came to ComfyUI with its 0.45.0 release (2026-11-10): an older server rejects
its conditioning node, and the error says to update. The Local AI setup pinned 0.45.0 for it
(2026-11-12; 0.46.0 since 2026-12-01) and offers it unticked (only Everything has it), with the files of ComfyUI's
templates from `Comfy-Org/MiniMax-H3-Image` (ungated, as MiniMax's own repository is): 49.3 GB,
none shared with another model. A setup that installed an older engine adds 0.45.0 beside it
(about 2 GB) the next time it installs anything; the older engine's folder stays. Every graph
LayerShop builds, for every architecture and task, was checked against ComfyUI 0.45.0's own
validation (the NVIDIA build, unpacked by the setup and started on the processor) on
2026-11-12. Not yet rendered with a real model here. The weights are under
MiniMax's community licence, which asks for MiniMax's written permission above US$1M annual
revenue or for hosted services.

**SenseNova U1.6** (from SenseNova) generates and edits with one checkpoint that holds the
model, its text encoder and its decoder. It follows ComfyUI's SenseNova U1.6 templates (Text to
Image, Image Edit) in their Turbo mode:

- **Files** (`Comfy-Org/SenseNova-U1`): the checkpoint `sensenova_u1.6_8b_mot_int8_convrot`
  (17.6 GB; `_bf16`, 35.1 GB, is the same model) and the 8-step LoRA
  `sensenova_u1.6_8b_mot_8step_lora_bf16` (0.8 GB). Scan Server finds either checkpoint, and
  sets the model up in Turbo mode only when the LoRA is on the server.
- **Turbo and Quality.** With the LoRA (its settings' **Speed LoRA**): 8 steps, CFG 1. Clear it
  for the templates' Quality mode, 50 steps at CFG 4.
- **Four megapixels**, as the templates render; edges are multiples of 32, at most 4096.
- **An edit** attaches the picture and the references, in order, to both prompts
  (*HiDream-O1 Reference Images*), and *SenseNova Conditioning* encodes them with the prompt.
  It takes four references, five pictures in all (ComfyUI's guide: up to five reference images).
  The instruction is sent as typed.
- Not run: the templates' prompt writer (Qwen 3.5 9B, a different file for text to image and for
  edits), use the panel's Enhance instead; and their self-correction passes (the model reviews
  and redraws its picture up to five times). A LayerShop render is the templates' with both
  switched off, so it can differ from what the templates make with their defaults.

SenseNova U1.6 came to ComfyUI with its 0.46.0 release (2026-11-18): an older server rejects
its conditioning node, and the error says to update. The Local AI setup pinned 0.46.0 for it
(2026-12-01; 0.48.0 since) and offers it unticked (only Everything has it): 18.4 GB, none shared with another
model. Code and weights are Apache 2.0. Not yet rendered through LayerShop; masked edits
(a selection) are untested with it.

It loads the int8 Qwen 3 VL 4B (`qwen3vl_4b_int8_convrot`, FLUX.3 Klein's), not the template's
bf16 one: the deer and the hat edits came out the same at the same speed (52 s, 50 s), and the
setup then downloads 8.9 GB less.

**Custom workflow.** For anything the built-in graphs don't cover (prompt enhancers, custom
nodes, LoRAs on a graph of your own): in ComfyUI use **Workflow › Export (API)** and paste the JSON. Put
`%prompt%`, `%negative%`, `%width%`, `%height%`, `%seed%`, `%steps%` and `%cfg%` where those
values go; a field that is exactly a numeric placeholder (`"%width%"`) becomes a number. The
workflow needs a Save Image or Preview Image node.

To inpaint with a custom workflow, give it two **Load Image** nodes whose `image` is `%image%`
and `%mask%`: PhotoCraft uploads the picture and the mask to ComfyUI's input folder (as
`photocraft_inpaint_image.png` and `photocraft_inpaint_mask.png`, replaced each time) and fills
in their names. The mask file is transparent where to paint, so the second node's **MASK**
output is the mask. `%denoise%` is a restyle's Strength (1 for text to image and for a fill).

**Starting from one of the app's own workflows.** After a render with a local model, the AI Gen
panel's **Advanced › Save ComfyUI Workflow…** saves the workflow ComfyUI ran for it, in API
format, as a `.json` file (`ai.lastWorkflow`; for a batch, its last image). Open it in ComfyUI
(**Workflow › Open**, or drop it on the canvas) and change samplers, steps or nodes there; its
pictures are the ones last uploaded to ComfyUI's input folder. To use the changed workflow in
the panel, export it again with **Workflow › Export (API)**, add a model whose architecture is
**Custom workflow**, paste it, and press **Fill In Placeholders** under the box
(`comfy::with_placeholders`): it puts `%prompt%` in the text the samplers' positive conditioning
comes from (followed up its links), `%seed%` in every whole-number `seed` and `noise_seed`,
`%width%` and `%height%` in an empty latent's size, and `%image%` and `%mask%` where it loads
the files above. The negative prompt, steps and CFG stay as the workflow has them. Checked by
a test that exports every built-in graph that renders without files, fills in its placeholders
and renders a new prompt and seed through it; not yet tried by hand in ComfyUI.

## Cloud models

| Provider | Models | Size |
|---|---|---|
| OpenAI | `gpt-image-2.6-sunburst`, `gpt-image-2.6-flare` (2026-11-04; also animated GIFs, see *Animate (GIF)*), `gpt-image-2.5-sunburst` (most capable), `gpt-image-2.5-flare` (fast), `gpt-image-2`: any size. The deprecated `gpt-image-1.5` / `gpt-image-1` still work, with three fixed sizes | from the selection's shape and Render size (MP) |
| Google Gemini | `gemini-nano-banana-3` (Nano Banana 3, 2026-12-08; also 1:4, 4:1, 1:8 and 8:1), `gemini-nano-banana-2.1` (Nano Banana 2.1), `gemini-3-pro-image-preview` (Nano Banana Pro), `gemini-3.1-flash-image-preview` (Nano Banana 2) | the closest supported aspect ratio at 1K / 2K / 4K |
| xAI | `grok-imagine-image-2.0` (Grok Imagine Image 2.0); quality auto / low / medium | the closest supported aspect ratio at 1K / 2K |
| Meta | `muse-image-2.0` (Muse Image 2, 2026-12-16), `muse-image-1.0` (Muse Image) | Muse Image 2: from the selection's shape (up to 4:1) and Render size (MP), 0.3 to 4.5 MP, edges in multiples of 16. Muse Image: the selection's shape (up to 16:1); the model decides the pixels |
| Black Forest Labs | `flux-3-image` (FLUX 3 Image). The model id is the endpoint, so `flux-2-pro`, `flux-2-max`, `flux-kontext-pro` … work too | FLUX 3: the closest supported aspect ratio at 1K / 2K / 4K. Older endpoints: pixels, about 1 MP |
| OpenRouter | `qwen/qwen-image-2.1-pro`, `openai/gpt-image-2.6-sunburst`, `google/gemini-nano-banana-3`, `black-forest-labs/flux-3-image`, `bytedance-seed/seedream-5-5`. Any other image model OpenRouter lists works by its id (`author/slug`) | the closest of 1:1, 2:3, 3:2, 3:4, 4:3, 4:5, 5:4, 9:16, 16:9, 21:9 at 1K / 2K; OpenAI's models there take a quality instead of a size |

Each provider has one key, on the **API Keys** page (`XAI_API_KEY`, `META_API_KEY` and
`BFL_API_KEY` are read when none is saved). How the three newer ones are called:

- **xAI and Meta** answer one request with the image, as OpenAI does. An edit is sent as JSON
  with the pictures as data URLs (xAI: `image`, or `images` for several; Meta: `images`).
- **Black Forest Labs** takes a job and is asked for it every 1.5 s at the address its answer
  names, until it is ready; the image is then downloaded from a signed address. The key is
  sent only to `https://…bfl.ai` hosts: an answer that names any other address to poll is
  refused, and the download carries no key. A cancel stops the waiting (the API has none).
- None of the three takes a seed, a mask or a transparent background. Ticked **Supports
  inpainting**, they are sent the mask as a second picture with an instruction to change only
  that region, as Gemini is; the layer's mask hides whatever else they changed.
- **Cost.** xAI's answer says what the request cost and Black Forest Labs' how many credits
  it used (one cent each); the cost icon in the status bar shows that as *Last image $…*. Muse
  Image and Muse Image 2 are a flat $0.01 an image, shown as *Cost $0.010*.

**OpenRouter** is for those without a GPU or an account at each provider: one key, from
[openrouter.ai](https://openrouter.ai/settings/keys), reaches image models from several
providers, paid for from the credits on that OpenRouter account (PhotoCraft adds no charge of
its own and sees no payment). The same key serves Prompt Enhancement's OpenRouter choice
(`OPENROUTER_API_KEY` when none is saved). Requests go to its images API
(`POST https://openrouter.ai/api/v1/images`, OpenAI's images shape):

- A new image is asked for with `aspect_ratio` and `resolution` (`1K` or `2K`, the tiers every
  preset's endpoint lists); an edit sends the picture, then its references, in
  `input_references` as PNG data URLs, without a shape, so the answer takes the picture's.
  Pictures to edit are sent with a shorter side of 512 px at least.
- No model there takes a mask: as with Gemini, the mask goes as a second picture with an
  instruction. GPT Image 2.6, Nano Banana 3 and Seedream 5.5 list `background`, so their presets
  can return transparency; for another model, tick *Can generate it* only if its endpoint lists
  `background` on OpenRouter's model page.
- The image comes back in `data[0].b64_json`; the answer's `usage.cost` (US dollars) is shown
  as *Last image $…*. A 402 means the account is out of credits, a 403 that the prompt or a
  picture was flagged or the key's spending limit is reached.

The OpenRouter presets were written from OpenRouter's documentation and its list of image
models (`GET /api/v1/images/models`) on 2026-12-16. **Add Model** offers them; they are not
among the recommended models until they have been run against the live API.

These were added from the providers' documentation on 2026-10-13 and then run against the live
APIs from the app (text to image, one model each). They are among the recommended models.

**Add Model** offers all of these. Since 2026-11-26 a new installation lists GPT Image 2.6
Sunburst and Flare among the recommended models in place of 2.5 (2.6 also makes animated GIFs);
**Restore Defaults** adds them to an existing list. GPT Image 2.5 and 2 stay on offer for those who
prefer the look of their pictures. Nano Banana 2.1 (released 2026-10-06) is offered but not among the
recommended models: it has not been through the comparison, and Google documents it for the
Interactions API only. PhotoCraft calls the Gemini models through `generateContent`, which
Google says stays supported; if 2.1 answers that it is not available there, the error says so.

**Muse Image 2** (`muse-image-2.0`, released 2026-12-16) was added from Meta's documentation of
that day and run against the live API on 2026-12-18 (a creation, and an edit with one reference).
A new installation lists it among the recommended models in place of Muse Image, which stays
under Add Model; **Restore Defaults** adds it to an existing list. It uses the same key and endpoints. Unlike Muse Image it
renders the pixels it is asked for: a creation is sent the selection's shape at the model's Render
size (2 MP unless changed; Meta allows 1:4 to 4:1 and 262,144 to 4,608,000 pixels), and an edit
is sent at that size and told it, so the answer comes back in the picture's shape. It takes nine
references, ten pictures in all; its prompt names them `@Image1`, `@Image2`, …, so a prompt's
"image 2" (and a mention written out as `Luna (image 2)`) is sent as `@Image2`. Like Muse Image it
takes no seed, mask or transparent background.

**Nano Banana 3** (`gemini-nano-banana-3`, released 2026-12-08) is offered the same way, and is
called through Google's **Interactions API** (`POST v1beta/interactions`, `Api-Revision:
2026-05-20`) instead: `generateContent` answers an opaque picture in JPEG and has no field to ask
for anything else, while the Interactions API returns PNG. Its request also asks for a transparent
background when **Alpha Channel** is ticked (`background: transparent`), and takes the closest of
its aspect ratios, which add 1:4, 4:1, 1:8 and 8:1. Google has no free tier for it: the key's
project needs billing. Tried against the live API on 2026-12-10 (a transparent 1K picture, 2K
edits): the transparency is a real alpha channel, soft where it should be (steam), and an edit
comes back at the size of the picture it was given. With a selection, an edit (or a fill, with
**Supports inpainting** ticked) sends the selection as its mask: see *Changing by instruction*.

Not offered: Midjourney (no public API), Microsoft's MAI-Image (each user would need an Azure
Foundry deployment and its endpoint, not just a key), and Seedream and Qwen-Image 3.0 (possible
later: ByteDance's and Alibaba's APIs take a key, the latter one per region).

**Cost (Nano Banana 3).** Google prices an image by its size, whatever its shape: 1,120 tokens
at 1K, 1,680 at 2K and 3,780 at 4K, at $30 a million ($0.034, $0.050, $0.113). The status bar shows
that (`Est. cost $0.050 (2K) · last $0.061`). The last amount is billed from the tokens the answer
reports: the pictures and prompt sent ($1.50 a million), the image, and the model's thinking and
text ($7.50 a million), which add about a tenth. Rates from Google AI Studio's model page,
2026-12.

**Cost (OpenAI).** The cost icon in the status bar shows what the image should cost at the model's
quality and the selection's size, and what the last one was billed (`Est. cost ≈ $0.041–$0.053
(medium) · last $0.047`). The billed amount is exact: it comes from the tokens OpenAI reports in
its answer. The estimate uses OpenAI's published figures, which cover the three sizes of the GPT
Image 1 family and of GPT Image 2 at low, medium and high. OpenAI publishes no formula for other
sizes and no figures for GPT Image 2.5 (only an interactive calculator), so those are marked
`≈`, and `xhigh` / `max` show the token rate instead of a guess. `ai.generate` returns the billed
`cost`. Rates live in `crates/aigen/src/pricing.rs`; update them when OpenAI's prices change.

The **Model ID** is editable, so a newer model of the same API works without an update.

**API keys** are stored in `ai-keys.json` in the settings directory, apart from
the preferences (`config.toml`): preferences can be read by agents (`prefs.get`), keys cannot (`ai.keys`
reports only whether one is set). Without a stored key the provider's environment variable is used
(`OPENAI_API_KEY`, `GEMINI_API_KEY`, `XAI_API_KEY`, `META_API_KEY`, `BFL_API_KEY`, and for
prompt enhancement `OPENROUTER_API_KEY`, `ANTHROPIC_API_KEY`; the key of your own server has none). A key is sent only to its provider. The file is plain text;
protect it like any other credential on the machine.

## Prompt enhancement

**Enhance prompt**, beside the model at the top of the panel (the sparkles alone in a narrow
panel), has a cloud text model rewrite the prompt in the box: it adds what
an image model needs (the subject's details, the setting, composition, light, colour, style)
and keeps what the user wrote, their names, the text in quotes and `@mentions`. The rewrite
follows the task in front: a new image (Create), an instruction to an edit model (Change: it
stays an instruction, saying what to change and what to keep), what to paint in a selection
(Fill) or what a picture should become (Restyle). The image model chosen is named too.

**With a style preset chosen**, the prompt is written for it. The preset decides the look (its
sentence goes after the prompt when the image is generated), so the text model is told that
sentence and to describe only the content: the subject, what happens, the setting,
composition, mood and light. It must not repeat the preset's sentence or name a medium of its
own, and it drops the user's words for another look ("photorealistic", "shot on 85mm",
"cinematic 3D render" under Anime or Watercolour), since the preset replaces them. What the
preset can't show is spelled out: no colours for a monochrome one (Black & White, Pencil
Sketch, Line Art), a few broad colours for a limited palette (Pixel Art, Printmaking, Retro
Poster, Flat Vector), and no camera or lens words unless it is a photograph. It also gets a list
of look words to leave out, minus the ones the preset's own sentence uses (Cinematic keeps
"cinematic", Clay Model "photographed"): fast models follow a list better than a rule. A model
that copies the preset's sentence into its answer anyway has it taken out, so it isn't there
twice. Checked live on 2026-11-05 with OpenAI, Grok and Gemini: before, all three pasted the
sentence back, listed vivid colours under Black & White, and OpenAI and Grok kept
"photorealistic, 85mm" under Anime; after, none did. One case still slips through: a prompt
that names a different style outright (*an anime girl* with Natural Photo) can keep that style
with Grok's fast model.

Choosing another preset after an enhancement (or none) shows a warning in the status bar, with
**Enhance again**, which rewrites the prompt as it was typed for the preset chosen now.

While the answer is awaited the prompt box is veiled: a band of light sweeps across it and a
bar runs along its foot (no service says how long it will take), with what it is waiting for
and for how long (*Waiting for OpenAI (gpt-5.4-mini)… 3 s of 60 s*) and **Cancel**, which ends
the wait at once and leaves the prompt as it was. The answer replaces the prompt. **Shift-click** the
button to put back the one typed (it reads *Restore prompt* while Shift is held over it, and its
tooltip says so); the sparkles in the status bar say who wrote the prompt and do the same when
clicked. Typing in the prompt makes it yours again, with nothing to go back to. **Ctrl+Z** in the
prompt box goes back too, past what was typed since, and Ctrl+Shift+Z forward again. Undo keys pressed in the
box never reach the document (`ai_gen_ui/prompt_undo.rs`). The box takes the focus when the answer comes, unless a
key or the mouse was pressed meanwhile.

**Preferences › Generative AI › Prompt Enhancement** has three tabs:

- **Local Models**: a text model on this computer, run by the local engine (below). One row
  per model: its radio button (one choice across this tab and Cloud Models), how fast it is
  (Fastest, Slowest, Slower with more detail), what it is for, its size, and **Installed** (a
  green check) or **Install**. The page opens on this tab when a local model is installed or
  chosen, else on Cloud Models. The last row, **Another model**, chooses any other file in the
  `text_encoders` folders the dialog lists (the loader's file types; GGUF isn't listed, as the
  engine can't load it): a text model the engine can write with, such as Gemma, Qwen3 or a
  Llama-type model. An image model's encoder (T5, CLIP) can't write: the error says so.
- **Cloud Models**: one row per service. Its radio button chooses the one that enhances (a radio
  group); then its model in a dropdown, a refresh button that asks the service for its models
  again, and its key: a key icon with a green check when it has one, a greyed key with a plus
  when not. A service without a key is greyed out: its radio button, model and refresh do
  nothing, and only the key button works. Either key button opens the API Keys
  page at that key (OpenAI, xAI and Gemini share their image models' cards there). The last row
  is **Your own server**, with its address under it (below).
- **Settings** (Save at the right, Restore Default before it): the prompt length (at most about
  10 to 400 words, 120 by default), the timeout
  (5 to 600 s, 60 by default) and the instructions the text model is given. The box starts with
  the built-in ones as editable text; **Save** keeps an edit at once (until then the tab says
  "Not saved"), **Restore Default** puts the built-in ones back in the box. Instructions equal to
  the built-in ones are stored as none, so they follow the app's when they improve. The length
  is a line of its own after the instructions, so it holds with the user's own too.
  **Save As** keeps the box's text under a name (up to 50 sets), and **Saved** puts one back in
  the box (Save then uses it); **Delete** forgets the one chosen there. Both are kept at once.
  **Local model sampling** (folded) sets how a local model picks its words: Temperature (0.01
  to 2, 0.7 by default), Top K (0 to 1000, 64), Top P (0 to 1, 0.95), Min P (0 to 1, 0.05) and
  Repetition penalty (0.5 to 2, 1.05), with **Restore Defaults**. Cloud services use their own.

| Service | Default model | Key |
|---|---|---|
| OpenRouter | `google/gemini-3.5-flash-lite` (any of its models by id, e.g. `anthropic/claude-haiku-5.5`) | the OpenRouter image models' key (`OPENROUTER_API_KEY`) |
| OpenAI | `gpt-5.4-mini` | the OpenAI image models' key |
| xAI (Grok) | `grok-4.20-0309-non-reasoning` | the xAI image models' key |
| Google Gemini | `gemini-flash-lite-latest` | the Gemini image models' key |
| Anthropic (Claude) | `claude-haiku-5-5` | its own (`ANTHROPIC_API_KEY`) |

The defaults are fast models that write well: measured on 2026-11-04 with the live APIs, OpenAI
answered in 1.6 to 2.9 s, Grok 4.20 non-reasoning in 1.2 s and Gemini Flash Lite in about 1 s
(Grok 4.7 and Gemini Flash took 4 to 8 s for prompts no better). OpenRouter and Anthropic were
built from their documentation and checked against fakes only: no key for them was at hand.
Opening a service's model dropdown the first time asks it which of its models answer in text
(with its saved key; OpenRouter's list is public), and the refresh button asks again. The
dropdown has the default first, then what was listed, filtered by what is typed in its field;
an id it doesn't list can be typed there and chosen with **Use "…"**.

### Your own server

**Your own server** (#35) is any that answers OpenAI's Chat Completions requests: Ollama, LM Studio,
llama.cpp, vLLM, or a company's gateway. Its row works once there is an address; the model is
chosen from what the server lists, or typed, and is chosen by itself when the server has only one. A key
is optional. Requests go to `<address>/chat/completions` and `<address>/models`, nowhere else.

The address is read leniently (`enhance::own_server::base`), and the line under it says where
prompts are sent: `localhost:11434` is `http://localhost:11434/v1`; without a path `/v1` is added;
the address of one of its endpoints is read as the API's; without a scheme it is http for a
computer nearby (localhost, a private address, a name without a dot) and https for any other. Plain http
to a server that isn't nearby works, with a warning. A user name or password in the address is
refused: that is what the key is for.

Refreshing the list asks the address as typed, before OK. The saved key goes with it only when
that is the saved address. Reasoning a model writes before its answer (up to `</think>`) is
taken off; a model that reasons takes longer, so the timeout may need raising, as it may for the
first request, while the server loads the model. Checked on 2026-12-20 with Ollama (Llama 3.2,
Gemma 3, Qwen3, DeepSeek-R1); other servers were not at hand.

### On this computer

With a local model chosen, Enhance needs no key and sends nothing away. The engine the Local
AI setup installed (or the user's own ComfyUI) is started if it isn't running, as for a local
image model, and runs a three-node workflow (`comfy::text_workflow`): **Load CLIP** with the
model's file, **Generate Text** and **Preview as Text**, whose output is read back from
`/history/<id>` (`comfy::parse_text_history`). No image model runs. It is the same Load CLIP →
Generate Text code HiDream O1's own prompt writer uses (`comfy::write`). Generate Text runs
with thinking off, the built-in chat template, the instructions above as its system prompt,
the sampling the Settings tab sets, and the answer capped at `words × 1.6 + 64` tokens (64 to
1024); a random seed each time. With
a style preset, its rules are also put after the prompt, as a short reminder: small models
follow what is next to the prompt better than the system prompt. Progress says "Loading …",
then "Writing with … N s of T s"; Cancel interrupts the engine and takes the job off its queue.
The engine keeps only the last workflow's model loaded and frees it for image generation when
that needs the memory.

| Model | Role | File (`text_encoders/`) | Size |
|---|---|---|---|
| Gemma 4 E2B IT (default) | the smallest; everyday enhancement | `gemma4_e2b_it_int8_convrot.safetensors` | 5.2 GB |
| Qwen3 4B | an alternative to compare instruction following and writing | `qwen_3_4b_fp8_mixed.safetensors` | 5.6 GB |
| Gemma 4 E4B IT | larger, for more memory | `gemma4_e4b_it_fp8_scaled.safetensors` | 9.1 GB |

Checked against ComfyUI 0.43.0, the pinned engine then (its graph also passes 0.45.0's validation): its text encoder loader recognises Gemma 4
E2B and E4B and Qwen3 4B (`detect_te_model`; Qwen3 4B loads as Z-Image's encoder, whose
tokenizer takes a system prompt and closes the thinking block when thinking is off), and Generate
Text (`comfy_extras/nodes_textgen.py`) and Preview as Text (`nodes_preview_any.py`) are core
nodes. Run live on 2026-11-05 on that engine (RTX, models already on disk), model load
included: Gemma 4 E2B 1.5 to 6 s, Gemma 4 E4B 5 to 7 s, Qwen3 4B 10 to 18 s. Under Anime, E2B
dropped "photorealistic, shot on 85mm" once the reminder followed the prompt; under Black & White
E4B named no colours, E2B kept "blue vase" and Qwen3 4B kept the colours the user typed: the
small models follow the style rules less surely than the cloud ones.

The files are found the way Manage Models finds image models: Local Models reads the models
folders the dialog lists (`ai.setup.modelFolders`), and `ai.enhanceLocalModels` checks the
setup's folder and the user's added ones on disk (at the pinned size). **Install** downloads a
missing one with the Local AI setup's downloader (`ai.enhanceInstall`, a cancellable job): the
files are pinned in the manifest with their sizes and sha256s, from Comfy-Org's `gemma-4` and
`Z-Image-Turbo` repositories, and a stopped download resumes. Without a Local AI setup the tab
offers **Set Up Local AI…** instead.

A prompt Enhance wrote is not rewritten again inside the image workflow: the panel passes
`ai.generate {"enhanced": true}` while the prompt is the enhanced one (typing in it makes it the
user's again), and a model with a prompt writer of its own (HiDream O1, Ideogram 4.6) then leaves it as it
is.

Words the user quoted (text to be drawn) keep their quotes: a model that kept the words but
dropped the quotes has them put back (`enhance::keep_quotes`, for every service).

Requests go to each provider's chat API: OpenAI, xAI and OpenRouter the Chat Completions shape
(`/v1/chat/completions`, a system and a user message; so does your own server), Anthropic `/v1/messages` (`x-api-key`,
`anthropic-version: 2023-06-01`), Gemini `models/{id}:generateContent` with
`systemInstruction` (the key in `x-goog-api-key`, never in the address). The answer is cleaned
of code fences, a "Prompt:" label and quotes around it. The request is sent on a helper thread
that the job watches ten times a second: that is how Cancel and the timeout end the wait at
once, and how the elapsed time is reported, over a transport that blocks.

## For agents

Everything is a command (`photocraft-cli commands | grep '^ai\.'`):

| Command | |
|---|---|
| `ai.generate {"prompt", "model"?, "alpha"?, "seed"?, "rect"?, "mask"?}` | generate onto a new layer; a background job |
| `ai.generate {"prompt", "mode": "inpaint", "strength"?, "context"?, …}` | repaint the selected part of the active pixel layer onto a new masked layer; needs a selection and pixels under it. `cargo run -p photocraft-engine --example ai_inpaint` runs it (and, with `img2img` in place of the rectangle, image to image) against a real server without the app |
| `ai.generate {"prompt", "mode": "img2img", "source"?: {"layer": id} or {"document": id}, "strength"?, …}` | redraw a layer in place, or another open document fitted to the area, onto a new layer |
| `window.panel.aiGen.loadPrompt {"layer"?: id}` → `{loaded}` | a shell command (the running app): put the prompt a generated layer was made with into the panel's prompt box, like its Load from layer button (the prompt and the model it was made with, when still offered, with its LoRAs; a layer laid out in regions brings them back too; tab and settings stay); the active layer without `layer`. `loaded` is false for a layer that was not generated or has no prompt, and while a generation runs |
| `ai.mask {"paint"?: bool, "clear"?: bool}` | paint the area to inpaint, or to scope an edit, instead of selecting it: Quick Mask, started empty, tinted where selected; then `paint.stroke {"target": "quickMask", "color": "#ffffff"}` adds to it. `ai.generate` leaves the mode itself, for `inpaint` and for `imgEdit` |
| `ai.generate {"prompt", "mode": "imgEdit", "source"?, "references"?: [{"layer": id} or {"document": id}, …], "quality"?: "draft"/"standard"/"detail", "context"?, …}` | change a picture following the prompt as an instruction, onto a new layer; with a selection only the part around it is sent, and the layer is masked by it. `--example ai_inpaint` runs it with `edit` or `edit:x,y,w,h` in place of the rectangle |
| `ai.sources {"mode"?: "img2img"/"imgEdit"}` | what img2img (or an edit, and its references) can start from now: the active document's layers with pixels, the other open documents, for an edit also the active document itself, and which is the default |
| `ai.models` | the models, whether each can run now, generates from a prompt (`generate`), is offered for inpainting (`inpaint`), edits (`edit`) and how many `references` an edit with it takes, the layout format of a model trained on boxes (`regions`: `moss`, `ideogram`, `flux3`, `fibo`; null for the others), and the LoRAs its settings offer (`loras`: `[{file, name, strength, trigger}]`; null for a model that takes none) |
| `ai.modelPreset {"model", "load"? \| "save"? \| "delete"?: name}` → `{model, presets, preset}` | a model's presets: save its settings under a name (replacing one of that name), put a preset's settings on it, or delete one; none of the three lists them. `preset` is the one whose settings the model has now. `ai.models` lists each model's `presets` and `preset` too |
| `ai.regions` / `ai.setRegions {"regions": [{"id"?, "kind"?, "caption"?, "text"?, "rect"?: [x, y, w, h], "color"?, "fill"?, "fillOpacity"?}, …]}` | the active document's regions, front to back / replace them (an entry with an id changes that region, one without is new and needs a `rect`; order is depth). One History step |
| `ai.region.set {"id", …fields}` | change one region; `"coalesce"` merges a run (typing) into one step |
| `ai.layoutPrompt {"prompt", "model"?, "regions"?, "rect"?}` → `{text, format, area}` | what `ai.generate {"regions": true}` would send that model: the panel's copy button |
| `ai.setLayerPrompt {"layer", "prompt", "coalesce"?}` → `{layer, prompt}` | change the prompt an AI layer keeps (what Load from layer brings back); refused for a layer not made with AI Gen. `ai.setRegions` and `ai.region.set` take `"layer"` too: that AI layer gets the document's regions in the same History step |
| `ai.generate {"prompt", "regions": true or [...], …}` | a text to image laid out in the document's regions (or those given), with a model trained on boxes; `modelPrompt` in the result is the layout sent |
| `ai.generate {"prompt", "loras": [{"lora", "strength"?}, …], …}` | stack up to five LoRAs on a local model: `lora` is one of the model's (by file or name, see `ai.models`) or a file of the server's `models/loras`; `strength` −10 to 10, unasked the one its settings start it at, else 1. Their trigger words are added to `modelPrompt`. Refused for a model that takes none |
| `ai.comfyModels {"url"?}` | the model files a ComfyUI server has |
| `ai.server.status` / `ai.server.find` / `ai.server.start` / `ai.server.stop` | the local server: state, how the running one was started, start it now in the background (what the app does at launch with `comfyStartWithApp` on), stop the one PhotoCraft started |
| `ai.setKey {"provider", "key"}` / `ai.keys` | set a key for this session / which providers have one (`openrouter`, `anthropic` and `ownServer` are prompt enhancement's own; `openai`, `xai` and `gemini` serve both) |
| `ai.enhancePrompt {"prompt", "mode"?: "txt2img"/"imgEdit"/"inpaint"/"img2img", "model"?, "provider"?, "textModel"?, "timeout"?, "words"?, "style"?}` → `{prompt, original, provider, textModel, style}` (`provider: "local"`: a local model on the engine; `textModel: "file:<name>"` another file in its `text_encoders` folder) | rewrite a prompt with the service in `integrations.ai.enhance` (or the one given); a background job, cancellable, that changes no document |
| `ai.lastWorkflow` → `{workflow, model, mode, fileName}` | the workflow (ComfyUI's API format) ComfyUI ran for this session's last local render, to save and open in ComfyUI; an error before one |
| `ai.enhanceModels {"provider"?, "server"?}` → `{provider, models, default}` | the models a service offers for enhancing (`server`: the address of `ownServer`, else the one in the preferences; an agent can't give one) |
| `window.panel.aiGen.enhance` / `window.panel.aiGen.restorePrompt` → `{restored}` | shell commands (the running app): press the panel's Enhance (its prompt, task and model; the answer lands in the prompt box) / put back the prompt typed before it (Shift-click on the button) |
| `window.panel.aiGen.style {"style": id\|""}` → `{style}` / `window.panel.aiGen.batch {"count": 1..10}` → `{count}` | shell commands (the running app): choose the panel's style preset (`""`: No preset) / how many images Generate makes |
| `ai.styles` → `{styles: [{id, name, group, groupName, description, prompt}], groups}` | the style presets `ai.generate`'s `style` takes, in the picker's order, with the sentence each adds |
| `ai.generate {"prompt", "style"?: id, "count"?: 1..10, …}` | `style` adds that preset's sentence after the prompt (`modelPrompt` shows it; the layer keeps the id); `count` makes that many images, a layer each, in one undo step: the result's `layers` and `seeds` list them bottom to top, `layer` and `seed` are the last's, `cost` is their total, and `stopped` says why a batch ended early (the images made are kept) |
| `ai.splitLayers {"layer"?, "layers"?: [names] or "a, b", "count"?: "auto"/3..6, "pixels"?: "original"/"model", "size"?: "1K"/"2K"}` → `{group, layers: [{id, name}], source, pixels, redrawn, shadows, cost}` | split a pixel layer into a filled background and one layer per object with Nano Banana 3 (a Gemini key; billed per picture), in a new group above the layer, which is hidden; a background job, one undo step. `window.panel.aiGen.split` opens the panel on the Split tab |
| `ai.setup.probe` | what this machine has for local models: system, graphics card and memory, drives, an existing ComfyUI, whether the download hosts answer; and the rows the wizard's first screen shows. Changes nothing; a background job |
| `ai.setup.manifest {"vramGb"?}` | what the setup can install: models with their files, sizes, licences, whether each is installed (`linked`: only because the user's own models folders have its files) and how it suits a card of that size; presets with shared files counted once |
| `ai.setup.modelFolders` | the user's own models folders the installed engine reads. **Setting them (`folders`) is refused to agents**, like the rest of the setup |
| `ai.setup.plan {"models"?, "route"?, "variant"?, "recheck"?}` | what a setup would download and the room it needs, given what is on disk. Changes nothing |
| `ai.setup.status` | the setup that is running (steps, bytes, speed, time left) or how the last one ended; the setup's record (with `extraModelsDirs`); what is installed now, and the engine's model files (its own and those of the user's folders) |
| `ai.setup.hfStatus` | the Hugging Face sign-in: signed in or not, as whom, how (`oauth`, `token`), whether Sign in is available and a token is on this PC. Never a token |
| `ai.setup.hfAccess {"models"?}` | where each gated model stands (`signIn`, `licence`, `ready`): one `HEAD` of its gated file. Renews a sign-in about to expire. A background job |
| `ai.setup.start`, `ai.setup.cancel`, `ai.setup.repair`, `ai.setup.remove`, `ai.setup.hfSignIn`, `ai.setup.hfSignOut`, `ai.setup.setToken`, `ai.setup.hfUseFound` | install, stop, fix, delete, sign in and out of Hugging Face, an access token, the token found on this PC. **Refused to agents**: they download and start a program, delete files, or sign in, and are the user's to do from the wizard. So is `ai.setup.plan` with a folder or a server listing of the agent's choosing |
| `ai.setup.open {"page"?, "route"?, "open"?}` | a shell command (the running app): open the wizard, on a screen (`pc`, `location`, `models`, `install`, `ready`), or close it |

`ai.models` returns every model with `listed` (offered in the panel) and, as `listed`, the ids
the panel offers in its order.

Settings live at `integrations.ai` (`prefs.get` / `prefs.set`), whatever the dialog calls the
section; `edit.preferences.generativeAi` returns them, and in the app opens the dialog there. The panel's state is
`ai_gen` in the UI state that `ui.inspect` returns: `mode` (`create` or `edit`), `task` (Edit's:
`change`, `restyle`, `removeBg`, `upscale` or `split`), `method` (`instruct` or `fill`, for a model that changes a picture both
ways), `model` (Create and Restyle), `editModel` (Change), `maskBrush`,
`imgSource`, `imgStrength`, `editSource`, `editReferences`, `editQuality`, `prompt`, `alpha`,
`seed`, `lastSeed`, `advanced`, `loras` (by model id: `[{file, strength, on}]`), `style` (the
preset's id; empty: none), `batch` (1 to 10), `createTask` (Create's: `prompt` or `regions`), `region` (the
region selected), `beforeEnhance` (the prompt typed before the last Enhance, while it can be
restored). Prompt enhancement's settings are `integrations.ai.enhance`: `provider`, `models`
(by provider), `timeoutSeconds`, `words`, `instructions`. The panel's tabs and tasks are the shell's; `ai.generate`'s `mode`
names the technique (`txt2img`, `inpaint`, `img2img`, `imgEdit`), as before.

A generated layer carries its settings as `generation` in the layer tree (`document.inspect`
and the like): `{mode, model, modelName, prompt, strength, context, alpha, seed, source, references, quality}`
(and `regions`, for one laid out in regions, `loras`, `[{file, name, strength}]`, for one
made with LoRAs, and `style`, for one made with a style preset), named
as `ai.generate` names its params, so they can be passed straight back to it. In the code it is
`photocraft_doc::Layer::generation`.

## Code map

- `crates/aigen` (L4): models and settings, the ComfyUI workflows (`comfy.rs`), cloud requests
  (`cloud.rs`), size rules (`size.rs`), model detection (`detect.rs`), and the one network seam,
  `Transport` (`http.rs`; `UreqTransport` on native, none on wasm). Everything but the transport
  is pure and tested without a network. Try a workflow against a real server with
  `cargo run -p photocraft-aigen --example generate -- http://127.0.0.1:8188`; add
  `inpaint image.png mask.png [strength]` after the output file to try an inpainting, or
  `edit image.png [mask.png]` an edit (`PHOTOCRAFT_REFERENCES=a.png,b.png` adds references).
- `crates/engine/src/ai_cmds.rs`: the commands. The app shell sets `Session::ai.transport`.
- Background removal: `crates/aigen/src/bg_removal.rs` (the models and workflows),
  `crates/engine/src/ai_bg_cmds.rs` (`ai.removeBackground`, `ai.removeBackgroundModels`,
  `ai.removeBackgroundInstall`), `crates/ui-egui/src/ai_gen_ui/remove_bg.rs` (the tab, the canvas
  dots and the Preferences page).
- Splitting into layers: `crates/aigen/src/split.rs` (the prompt and the request),
  `crates/engine-core/src/ai_split_cmds.rs` (`ai.splitLayers`: padding, placing, keeping the
  original pixels) and `ai_split_cmds/shadows.rs` (the shadows the model left out),
  `crates/ui-egui/src/ai_gen_ui/split.rs` (the tab).
- Upscaling: `crates/aigen/src/upscale.rs` (the models and workflows),
  `crates/engine-core/src/ai_upscale_cmds.rs` (`ai.upscale`, `ai.upscaleModels`,
  `ai.upscaleInstall`; tiling, and the two results), `crates/ui-egui/src/ai_gen_ui/upscale.rs`
  (the tab, Image › AI Upscale and the Preferences page).
- Node packs: `crates/aigen/src/nodes.rs` (how a pack is pinned; the upscalers' packs are in
  `upscale.rs`), `crates/engine-core/src/ai_nodes.rs` (where a pack goes in the setup's engine,
  and which of its files are missing).
- Style presets: `crates/aigen/src/style.rs` (the presets and their sentences),
  `crates/ui-egui/src/ai_gen_ui/styles.rs` (the Style button and picker), thumbnails in
  `assets/ai-styles` (512 px JPEGs). `GEMINI_API_KEY=… cargo run -p photocraft-aigen --example
  style_thumbs -- out/ [id,…]` renders them again with Nano Banana Pro from each preset's own
  sentence (scale to 512 px and save as JPEG to ship); change the subject in that example.
- Prompt enhancement: `crates/aigen/src/enhance.rs` (services, settings, requests, answers,
  model lists, the watched send), `crates/engine/src/ai_enhance_cmds.rs` (`ai.enhancePrompt`,
  `ai.enhanceModels`), `crates/ui-egui/src/ai_gen_ui/enhance.rs` (Enhance, the veil, the
  settings page). `cargo run -p photocraft-aigen --example enhance -- openai,xai,gemini "a cat"`
  tries the real services (keys from the environment; `list` in place of the prompt lists
  models). The snapshot's `--ai-setup-demo enhance|enhanced|enhance-prefs` draws the panel
  waiting, the panel after, and the settings page, against a stand-in service.
- `crates/ui-egui/src/ai_gen_ui.rs`: the panel and the Preferences › Generative AI page.
- `crates/aisetup` (L4, on top of `aigen`): the Local AI setup. `manifest.json` and
  `manifest.rs` (what can be installed: the pinned ComfyUI builds and the model files, each
  listed once), `probe.rs` (what the machine has), `plan.rs` (a pure function from manifest,
  choices and disk to the steps; every step knows whether it is done), `fetch.rs` (the streaming
  network seam and its redirect policy; `UreqFetch` on native), `download.rs` (one file: resume,
  sha256, retries), `unpack.rs` (7z with the path and size guards), `runtime.rs` (the engine's
  launch line, model paths, removal), `configure.rs` (the settings a setup leaves), `install.rs`
  (the worker that runs a plan, two downloads at a time), `state.rs` (the record that makes
  a setup resumable) and `hf.rs` (Hugging Face for the gated models: Sign in with PKCE and its
  loopback listener, refresh, userinfo / whoami, the access check, the token found on this PC). Everything but `UreqFetch` and the probe's system calls is tested without
  a network: the tests run whole setups against a fake network and engine.
  `cargo xtask ai-manifest` compares the manifest with what GitHub and Hugging Face serve now
  (a gated file through Hugging Face's tree API: its path and size, the sha256 being shown only
  to someone signed in), so a renamed or moved file fails it;
  `cargo run -p photocraft-aisetup --example archive_contents -- <build.7z>` measures a new
  ComfyUI build (unpacked size, longest path) from its header alone.
  `cargo run --release -p photocraft-engine --example ai_setup -- <folder> install [model-id ...]`
  runs a real setup without the app (the same `ai.setup.*` commands, its own folders, the app's
  settings untouched); run again, it continues; `remove` deletes what it installed.
- `crates/engine/src/ai_setup_cmds.rs`: the `ai.setup.*` commands. The app shell sets
  `Session::ai_setup.env` (the downloader, the default folders, the record's file). A setup is
  not a session job (those are cancelled by Esc): it has a worker of its own, and `poll` applies
  its result to the preferences as they are when it ends.
- `crates/ui-egui/src/ai_setup_ui.rs`: the wizard window, its state (`ai_setup` in the UI state
  that `ui.inspect` returns) and its ways in. `ai_setup_ui::demo` is a stand-in network and
  engine: `cargo run -p photocraft-ui-egui --example snapshot -- --ai-setup-demo
  pc|location|models|install|ready|env` draws any screen offscreen without downloading anything
  (also `models-hf`, `models-licence`, `models-ready`, `sign-in`, `sign-in-licence`, `close`).
