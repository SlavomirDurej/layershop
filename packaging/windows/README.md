# Windows packaging

## LayerShop upgrades

LayerShop installs per machine. Keep its UpgradeCode stable across releases. The old
PhotoCraft family in `layershop-upgrade.wxi` is detection-only. A single matching
LayerShop name, publisher and previous install path allow a legacy MSI upgrade.
Windows Installer removes that product inside the transaction, with the old
uninstall cleanup disabled by `UPGRADINGPRODUCTCODE`. Never run the old uninstaller
as a separate upgrade step. Keep the NSIS and MSI upgrade paths separate.

To exercise the installers, put `test-layershop-upgrade.ps1` beside the following
x64 packages in a read-only folder mapped into a fresh Windows Sandbox.

* `previous.msi` is a branded LayerShop preview with the old shared UpgradeCode.
* `new.msi` and `next.msi` are two independent builds with distinct ProductCodes
  and equal or increasing versions. Use versioned executables for both.
* `PhotoCraft.msi` is a dual-scope PhotoCraft installer, ideally the same numeric version.
* Optionally include `previous-setup.exe` and `layershop-setup.exe` for the NSIS migration.

Run `powershell -NoProfile -ExecutionPolicy Bypass -File .\test-layershop-upgrade.ps1`
inside the sandbox. The script checks both install orders, custom paths, both
PhotoCraft scopes, registration, desktop shortcut targets and opt-out, uninstall,
settings and local model retention.
It writes verbose MSI logs to the sandbox temp folder or `-Results`.

The [upstream installation policy checks](INSTALLATION.md) describe PhotoCraft's
dual-scope installer.

## Nightly build and signing boundary

`package.ps1 -Arch x64 -Nightly -BuildOnly` is for the secret-free compilation job.
It refuses signing credential variables and builds the GUI only, without CLI,
portable marker, installer or associations. Its `*-nightly.unsigned.zip` is an
internal intermediate, not the final feed artifact. There is no unsigned
publication switch.

The separate trusted producer signing job safely unpacks that new intermediate,
checks its exact identity/inventory, then invokes the existing backend:

```powershell
pwsh packaging/windows/sign.ps1 -Required -CheckOnly
pwsh packaging/windows/sign.ps1 -Required -Files <stage>/photocraft.exe
```

Missing or partial configuration fails. `-Required` verifies Authenticode and
a signer certificate after the existing signtool verification. Stable local
packaging keeps its existing optional-signing policy. The producer independently
verifies the final signature, PE identity and inventory before archiving under
the normal feed filename, and refuses to overwrite prepared outputs. It never
executes the payload in the signing step. Real keys belong only to that step,
not compilation. These interfaces do not configure or grant access to keys.

The signing-policy fixtures use generated dummy values and a mocked compiler
boundary; they do not prove real certificate signing or release readiness.
