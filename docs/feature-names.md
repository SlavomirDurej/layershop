# Feature naming

PhotoCraft names its own raw-processing workspace **RAW Develop**, the adjustment **RAW Develop Filter**, and its raw preferences **RAW Defaults**. All 34 shipped non-English catalogs use the new keys and localized labels.

## Compatibility boundary

The `filter.cameraRaw` command, raw preference IDs, Rust type names and serialized settings remain stable. Existing documents retain their own saved filter names. New filters get the neutral display name.

Adobe Camera Raw PSD/action descriptor class names, XMP namespaces and the settings-file compatibility descriptions are unchanged. Import/export mapping code and attribution are unchanged.

A Photoshop action's step name is stored in the action file, so a saved Camera Raw step keeps Photoshop's "Camera Raw Filter" wording and a loaded action round-trips unchanged. Only PhotoCraft's own step labels, menus and windows say RAW Develop Filter.

## Validation before readiness

Review menu and dialog layout in the supported interfaces, run the engine/UI tests and the existing PSD/action/XMP round-trip tests, and complete the normal platform gates. This is a feature naming change, not a legal determination.

The catalog cleanup removes 136 dormant rows for branded composer labels, PDF presets, old Photoshop defaults and the unused raw-opening label. No active non-localization call sites use those keys. Current PhotoCraft defaults and required compatibility descriptions remain intact. Regression guards cover production Rust display literals and catalog keys; explicit exceptions document interchange descriptions and identifiers.

## Expand Prompt (LayerShop, 2026-12-12)

Ideogram 4.6's option that rewrites a short prompt as a detailed caption with Ideogram's prompt-expanding LoRA is labelled **Expand Prompt** (the AI Gen panel's box) and **Expand Prompt LoRA** (the model's settings). Ideogram calls its own feature and the LoRA file Magic Prompt: that name is not our label (standards/naming.md rule 1). Tooltips and help may say the box uses "Ideogram's Magic Prompt LoRA", a factual statement about the file it runs (rule 3); the LoRA's file name stays as Ideogram publishes it.

Check: "expand prompt" and "prompt expansion" are ordinary descriptive words for this kind of feature, used by several unrelated image tools for their own prompt rewriting. The trademark register searches of rule 4 (USPTO, EUIPO/TMview, WIPO) were not run for this change; run them before the name goes upstream. Decision: use Expand Prompt in LayerShop.
