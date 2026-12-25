# Packages

The [Packages workflow](../.github/workflows/package.yml) builds the game for players who do not have Rust. It runs on pull requests that change packaging files, and by hand from the **Actions** tab once it is on `main`. A run started by hand can build the macOS package on an Intel machine, which often is free when the others are not. The files stay on the workflow run as artifacts: downloading them needs a GitHub account, and GitHub deletes them after the repository's retention period (90 days unless changed). Nothing is released, tagged or published.

| Package | Runs on | Contents |
|---|---|---|
| `statecraft-VERSION-windows-x64.zip` | 64-bit Windows with Direct3D 12 or Vulkan | `Statecraft.exe`, with its icon and no console window; needs no Visual C++ runtime |
| `statecraft-VERSION-macos-universal.zip` | macOS 11 or later, Apple silicon and Intel | `Statecraft.app` |
| `statecraft-VERSION-linux-x64.tar.gz` | 64-bit Linux with glibc 2.35 or later, X11 or Wayland, libxkbcommon, the ALSA library (`libasound2`) and a Vulkan or OpenGL driver | `statecraft`, icon, `statecraft.desktop` and `add-to-menu.sh`, which adds it to the applications menu |

Each also holds the terminal version (`statecraft-terminal`), the map, a short README, the MIT licence and a `licenses` folder. That folder covers the fonts, flags, data sources, Rust standard library and every linked crate. `scripts/package.py` collects the crate texts from the sources Cargo has already downloaded.

## Unsigned programs

The packages carry no developer signature, so the systems warn about them:

- **Windows** SmartScreen says it protected your PC. Choose **More info**, then **Run anyway**.
- **macOS** refuses the first start. Open **System Settings → Privacy & Security** and choose **Open Anyway**. The app has an ad-hoc seal, which Apple silicon requires of every program. It names no developer and does not satisfy Gatekeeper.
- **Linux** shows no warning. Some file managers ask before running a downloaded program.

Removing the warnings is the owner's decision, because it needs paid identities and repository secrets:

| Option | Effect |
|---|---|
| Apple Developer Program, Developer ID signature and notarization | macOS opens the app after its ordinary download question |
| Windows code-signing certificate or Azure Artifact Signing | Windows names the publisher; SmartScreen warnings fade as the signature gains reputation |
| GitHub release | A public download page without a GitHub account; needs a workflow with `contents: write` or a manual upload |
| Stores such as Steam or itch.io | Their own clients handle downloads and updates |

## Campaigns and settings

| System | Folder |
|---|---|
| Windows | `%APPDATA%\Statecraft\saves` |
| macOS | `~/Library/Application Support/Statecraft/saves` |
| Linux | `$XDG_DATA_HOME/statecraft/saves`, normally `~/.local/share/statecraft/saves` |

**Load campaign** and **Settings** show the folder and can open it. At start the game moves its working directory there, so relative paths typed in the Campaign menu are relative to that `Statecraft` folder.

- **Source checkout:** started from the repository root, the game keeps using `saves/` there.
- **Earlier versions** kept `saves/` wherever the game was started. The game looks in the folder it was started from, the program's folder and the home folder. Campaigns found there appear in **Load campaign** and **Continue**, and saving one writes to its original file. Monthly autosaves go to the new folder. Nothing is moved or deleted. Settings from there apply until you apply new ones.
- **Any other `saves/` folder**, including a checkout's, is not found by a downloaded game. Copy its files into the folder above.
- **If the folder cannot be written**, the main menu says so and names the folder used instead.

## If the game does not start

A missing graphics driver, window system or library, or a crash, produces a message in plain words. It goes to the terminal if there is one. Otherwise it is saved as `statecraft-problem.txt` beside the `saves` folder and opened in the usual text editor.

## Building and checking a package

On the system the package is for, with Python 3.11+:

```sh
cargo build --release --locked -p desktop -p headless
python3 scripts/package.py build --desktop target/release/desktop --headless target/release/headless --target x86_64-unknown-linux-gnu
python3 scripts/package.py check target/packages/statecraft-0.1.0-linux-x64.tar.gz
```

`check` unpacks the package, makes it read-only and runs the [native launch check](../CONTRIBUTING.md#native-launch-check) on it. It then starts the game normally with an empty home folder, requires the per-user save folder to appear, runs the terminal version for 30 days and confirms that the program folder is unchanged. On macOS it also opens the bundle the way Finder does. The workflow runs this on every platform and repeats it on an Intel Mac. Hosted machines use virtual or software graphics, so this does not certify real graphics cards, and it does not exercise the unsigned-program warnings.

`python3 scripts/build_icon.py` redraws the icon and its macOS and Windows forms.

**Adding a system library**, for example for sound: put the development package in `LINUX_BUILD_PACKAGES` and the runtime package in `LINUX_RUN_PACKAGES` at the top of the workflow. Name the runtime library in the table above and in `explain_crash` in `crates/desktop/src/player_files.rs`.
