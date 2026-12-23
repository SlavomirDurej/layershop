<h1 align="center"><img src="assets/app-icon/hicolor/128x128/apps/ai.storyteller.photocraft.png" width="38" alt=""> LayerShop</h1>

<p align="center">
  <strong>A free, open-source image editor with local and cloud AI</strong><br>
  Select part of a PSD and describe your edit.<br>
  Mask, blend or hide the result on its own layer.
</p>

<p align="center">
  <strong>Download the preview &nbsp; <a href="https://layershop.aardvarkstudios.net/download/#windows">Windows</a> ·
  <a href="https://layershop.aardvarkstudios.net/download/#linux">Linux</a></strong> ·
  <a href="https://layershop.aardvarkstudios.net/features/edits/">Try&nbsp;the&nbsp;demo</a> ·
  <a href="https://www.youtube.com/watch?v=1OcYR1I5Oec">Watch&nbsp;the&nbsp;tour&nbsp;(1:54)</a>
</p>

<p align="center">
  <a href="https://layershop.aardvarkstudios.net/features/workspace/"><img src="docs/images/layershop/workspace.webp" width="100%" alt="LayerShop workspace with a sunlit mountain valley on the canvas, drawing tools on the left and the AI Gen panel on the right"></a><br>
  <sub>Generated locally with Qwen Image 2.1 · <a href="https://layershop.aardvarkstudios.net/features/workspace/">Explore the workspace</a></sub>
</p>

LayerShop is a native image editor. Use brushes, masks, type, vector shapes and smart objects without setting up AI. When you want to generate an image, run a model on your GPU through ComfyUI or connect a cloud provider with your own API key.

[Website](https://layershop.aardvarkstudios.net/) · [Release notes](https://github.com/SlavomirDurej/layershop/releases) · [Getting started](https://layershop.aardvarkstudios.net/learn/) · [Issues](https://github.com/SlavomirDurej/layershop/issues)

## Watch LayerShop in action

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="https://www.youtube.com/watch?v=1OcYR1I5Oec"><img src="docs/images/layershop/top-10.webp" width="100%" alt="Top 10 new features in LayerShop"><br><strong>▶ Top 10 features</strong></a><br>
      <sub>See ten new features in under two minutes.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="https://www.youtube.com/watch?v=rpJ1AYB75po"><img src="docs/images/layershop/split-video.webp" width="100%" alt="A café table and its contents separated into layers"><br><strong>▶ Split into layers</strong></a><br>
      <sub>Move objects and make transparent cutouts.</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="https://www.youtube.com/watch?v=moeWpV3T2nM"><img src="docs/images/layershop/remove-background.jpg" width="100%" alt="LayerShop showing a portrait with curls against a transparent background"><br><strong>▶ Cut out a subject</strong></a><br>
      <sub>Remove backgrounds locally, even around fine hair.</sub>
    </td>
    <td width="50%" valign="top">
      <a href="https://www.youtube.com/watch?v=G9ndV7CT9UE"><img src="docs/images/layershop/regions.webp" width="100%" alt="A castle placed on a ridge between a sunset and snowy peaks"><br><strong>▶ Draw regions</strong></a><br>
      <sub>Draw boxes for the castle, mountains and setting sun.</sub>
    </td>
  </tr>
</table>

[AI upscaling](https://www.youtube.com/watch?v=fAT6pgC8gcg) · [Animated GIFs](https://www.youtube.com/watch?v=cFVIR7csiQc) · [From installation to a game scene](https://www.youtube.com/watch?v=4kALXL93MYg) · [All video guides](https://layershop.aardvarkstudios.net/videos/)

## Before and after

### Take a picture apart

Choose **Layer → AI Split into Layers** to put the woman, scooter and lemon tree on separate layers in a group above the original image. Hide all three and you can see how the model filled in the street behind them. Move just the scooter, or replace the entire background.

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/images/layershop/street.jpg" width="100%" alt="A woman in yellow, a mint scooter and a potted lemon tree on a sunny street"><br><sub><strong>Original</strong> · One flat image</sub></td>
    <td width="50%" valign="top"><img src="docs/images/layershop/street-background.jpg" width="100%" alt="The empty street with paving and walls filled in behind the hidden objects"><br><sub><strong>Background</strong> · Three object layers hidden</sub></td>
  </tr>
</table>

Splitting a picture with Nano Banana 3 sends it to Google. You’ll need a Gemini API key and Google charges per request.

### Turn a sketch into a finished scene

Ask for glass walls, warm interior lighting and birch trees at golden hour. Keep the sketch underneath and toggle the new layer to compare the roofline and perspective.

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/images/layershop/sketch.webp" width="100%" alt="Pencil drawing of a hillside house with a long flat roof"><br><sub><strong>Before</strong> · Architectural sketch</sub></td>
    <td width="50%" valign="top"><img src="docs/images/layershop/house.webp" width="100%" alt="The same house rendered in glass and concrete among sunlit birch trees"><br><sub><strong>After</strong> · Qwen Image 2.1 running locally</sub></td>
  </tr>
</table>

[Compare six edits and inspect the prompts](https://layershop.aardvarkstudios.net/features/edits/)

### More ways to edit

- **[Fill a selection](https://layershop.aardvarkstudios.net/features/fill/)** with a new object, remove a distraction or [extend the canvas](https://layershop.aardvarkstudios.net/features/selections/) beyond the original frame.
- **[Combine references](https://layershop.aardvarkstudios.net/features/references/)** from open documents. Name a layer `@Hat` or `@Scarf` and use it in a prompt.
- **[Upscale locally](https://layershop.aardvarkstudios.net/upscale/)** by up to 4×. Enlarge one layer or the whole document.
- **[Restyle a picture](https://layershop.aardvarkstudios.net/features/styles/)** with 24 presets, enhance a prompt and generate variations in batches. [Mix LoRAs](https://layershop.aardvarkstudios.net/features/loras/) to adjust how strongly each style comes through.
- **[Make an animated GIF](https://layershop.aardvarkstudios.net/features/animation/)** with a supported cloud model. Preview the frames on the timeline and export a loop.

<details>
<summary>More examples from the editor</summary>

![Two layers named @Hat and @Scarf used as references in the AI Gen panel](docs/images/layershop/references.webp)

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/images/layershop/room-before.webp" alt="Empty room with two windows and herringbone flooring"><br><sub>Before furnishing</sub></td>
    <td width="50%" valign="top"><img src="docs/images/layershop/room-after.webp" alt="Same room with a sofa, rug, coffee table and plants"><br><sub>One local edit with Qwen Image 2.1</sub></td>
  </tr>
</table>

</details>

## Download and setup

| Platform | Preview packages | AI setup |
| --- | --- | --- |
| [Windows 10 or 11](https://layershop.aardvarkstudios.net/download/#windows) · x64 | MSI installer or portable ZIP | Use the [local setup wizard](https://layershop.aardvarkstudios.net/download/#wizard), connect your own ComfyUI server or add a cloud key. |
| [Linux](https://layershop.aardvarkstudios.net/download/#linux) · Ubuntu 24.04 x86-64 | Experimental DEB or tarball | Connect an existing ComfyUI server or add a cloud key. [Linux instructions](packaging/linux/layershop.md) |

Preview packages are unsigned. Download from the [official releases](https://github.com/SlavomirDurej/layershop/releases) and check the SHA-256 sums for your platform. Windows SmartScreen may warn you. [Installation help](https://layershop.aardvarkstudios.net/download/#troubleshooting)

<details>
<summary>Windows portable edition and upgrades from earlier previews</summary>

For the portable ZIP, extract the folder and run `photocraft.exe`. Settings stay in `LayerShopData` beside it. The installed edition uses `layershop.exe` and `layershop-cli.exe`.

Close both editors and run the new LayerShop MSI **before** installing or updating PhotoCraft. Older MSIs could replace each other. The new MSI keeps your settings, recovery files and local AI downloads. If PhotoCraft already replaced LayerShop, install the new LayerShop MSI to reuse your existing profile. Keep the programs in separate folders.

Update custom shortcuts and automation paths. Use **Open with** to choose which editor opens `.pcraft` files. If you installed LayerShop with `setup.exe`, use the updated EXE installer from the release page for an in-place upgrade.

**0.9.0 Preview 1 only** appeared in Windows as PhotoCraft and shared its profile. The installer leaves that copy and its files alone. To reuse those preferences, close both apps and copy `preferences.json` from `%APPDATA%\PhotoCraft` to `%APPDATA%\LayerShop` before first launch, only if you recognise the profile and the destination has no preferences yet. Keep the original.

</details>

## Choose where AI runs

**On your PC** · The Windows wizard checks your NVIDIA GPU and available memory, installs a private copy of ComfyUI and downloads the models you choose. Allow about 25 GB to start. Larger models need more space. Once installed, local models can run offline without a per-image fee. [Check requirements](https://layershop.aardvarkstudios.net/download/#requirements)

**On your own server** · Connect to your existing ComfyUI installation on either platform. Save a local render’s workflow, adjust it in ComfyUI and import the exported API JSON as a custom workflow. [ComfyUI guide](https://layershop.aardvarkstudios.net/comfyui/)

**In the cloud** · Use your own provider key or access several models through OpenRouter. Requests go to the configured service, including any images you supply. Provider charges apply.

[Browse the model gallery](https://layershop.aardvarkstudios.net/models/) to compare capabilities. Check each model’s licence before commercial use. Some require sign-in or restrict commercial work.

<details>
<summary>See the model manager</summary>

![Model files and sampler settings for Qwen Image 2.1 in Preferences under Generative AI](docs/images/layershop/model-manager.webp)

</details>

## Built on PhotoCraft

LayerShop is an independent fork of [PhotoCraft](https://github.com/storytold/photocraft), the editor built by the ArtCraft team and its contributors. LayerShop adds the AI Gen panel, local setup, model and workflow management, and its own Windows and Linux packages.

The editor is written in Rust with egui and wgpu. It supports PSD and PSB files, adjustment layers, layer styles, ICC colour management and 8/16/32-bit colour. **Compatibility is still in development.** Keep originals and test complex files on copies. See the [editor roadmap](ROADMAP.md) and [compatibility assessment](docs/target-app-parity.md).

### Build and automate

Install Rust with rustup and follow the [platform setup instructions](docs/development.md). Source builds retain the `photocraft` crate and binary names.

```sh
git clone https://github.com/SlavomirDurej/layershop
cd layershop
cargo run --release -p photocraft
```

[Development and tests](docs/development.md) · [AI commands and workflows](docs/ai-generation.md) · [MCP automation](docs/mcp.md) · [Contributing](docs/contributing.md) · [Repository rules](AGENTS.md)

## Support and feedback

[Report a bug](https://github.com/SlavomirDurej/layershop/issues/new/choose) · [Ask a question or suggest a feature](https://github.com/SlavomirDurej/layershop/discussions) · [Report a security issue privately](SECURITY.md)

LayerShop is developed in spare time. You can [donate or commission a feature](https://layershop.aardvarkstudios.net/support/) to support development.

## License and credits

LayerShop is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. Copyright (c) 2026 ArtCraft Team and the PhotoCraft contributors. See [NOTICE](NOTICE) and [asset credits](ATTRIBUTION.md) for third-party licences and the sources of the demo images.

The ArtCraft name and logos are trademarks of the ArtCraft team and are not part of this project. LayerShop is independent and is not affiliated with, sponsored by or endorsed by the ArtCraft team, Comfy Org or Adobe Inc.
