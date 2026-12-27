# Indian Food Tycoon (Vada Pav stall)

A stylised 3D vada pav stall diorama: cook at the stove, serve customers, collect cash and upgrade your stall.
New in 0.2: detailed low-poly characters (chef, turbans, saris, caps), realistic lighting with soft
shadows and a warm sunset palette, cooking flames/smoke/sparks, swaying garlands and plants, a
street with auto-rickshaws, taxis and circling birds.

New in 0.3: hire a **Cashier** (₹200) who collects the cash pile for you, and a **Helper** (₹350)
who carries cooked vada pav from the stove to the queue. Staff stay hired in your save. The stall
also gets a glass snack display and a more detailed vada pav.

## Graphics quality
Realistic is the default (shadows, 4x anti-aliasing, filmic tonemapping, sparks and orbiting coins).
If your phone gets warm or runs slowly, open the pause menu and tap **Graphics: Realistic** to switch
to **Fast** (no shadows, no anti-aliasing, fewer effects). On a laptop press **G** to toggle it.

## Get the Android APK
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
On a laptop: WASD, arrows or click; Esc pause; F11 fullscreen; G graphics quality.

## Tests
`cargo test`
