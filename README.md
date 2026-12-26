# Indian Food Tycoon (Phase 1: Vada Pav stall)

## Get the Android APK (no Android tools needed on your laptop)
1. Unzip this project on your laptop.
2. Sign in at github.com and create a new repository.
3. Install GitHub Desktop, clone that repository, copy ALL the unzipped files into it
   (including the hidden `.github` folder), then Commit and Push.
4. On GitHub open the **Actions** tab, open the latest "Build Android APK" run and wait for it to finish.
5. Download **IndianFoodTycoon-apk** from the bottom of the run page and unzip it.
6. Copy the APK to your phone, tap it, and allow installing from that source.

If the run fails, copy the red error text and send it back to get it fixed.
This APK is signed with a temporary test key: for personal testing only, not the Play Store.
A new build has a new key, so uninstall the old app first (this erases its save).

## Controls
Drag anywhere to move. Stand next to a station to use it.
On a laptop: WASD, arrows or click; Esc pause; F11 fullscreen.

## Tests
`cargo test`
