# Life OS on the phone

Off since 2026-12-26: nothing listens, and Settings has no part for it. To bring it back, set `ON` in `src-tauri/src/link/mod.rs` and `PHONE` in `src/lib/link/on.ts` to `true`.

The laptop serves Life OS to the phone. Tailscale is a private network between your own devices. It carries Life OS to the phone with HTTPS, and nobody else can reach it.

Written for a large Android phone with Android and Chrome, checked against the pages linked here on 2026-12-22.

## On the laptop

1. Install Tailscale, version 1.106.6 today. Windows asks for admin, press Yes.

```powershell
winget install --id Tailscale.Tailscale -e
```

2. Click the Tailscale icon near the clock and choose **Log in**. [Tailscale: install on Windows](https://tailscale.com/kb/1022/install-windows)
3. Open the [Machines page](https://console.tailscale.com/admin/machines) and give the laptop a dull name, such as `laptop`. Step 5 makes this name public.
4. Open the [DNS page](https://console.tailscale.com/admin/dns) and turn on **MagicDNS**, if it is off.
5. On the same page press **Enable HTTPS**. Machine names then go on a public list of certificates. Your data does not. [Tailscale: HTTPS](https://tailscale.com/kb/1153/enabling-https)
6. In Life OS open **Settings > Phone** and turn on **Life OS on your phone**. The Tailscale address fills itself in.
7. Give Life OS to your private network. This stays on after a restart. [Tailscale: serve](https://tailscale.com/kb/1242/tailscale-serve)

```powershell
tailscale serve --bg --https=443 http://127.0.0.1:47615
```

8. Check it. The answer names your address and `127.0.0.1:47615`.

```powershell
tailscale serve status
```

## On the phone

1. Install **Tailscale** from the Play Store. [Tailscale: install on Android](https://tailscale.com/kb/1079/install-android)
2. Open it, press **Get Started**, and accept the VPN question.
3. Sign in with the same account as on the laptop.
4. On the laptop press **Show a code** in **Settings > Phone**. It works for 2 minutes.
5. Point the phone's camera at the picture and open the address in Chrome.
6. Type the 6 digits and press **Pair**.
7. In Chrome press the three dots, then **Install and create shortcut**, then **Install**. The words can differ a little. [Chrome: install a web app](https://support.google.com/chrome/answer/9658361?co=GENIE.Platform%3DAndroid)
8. Hold the Life OS icon for To-do, Gym, Photos and Jarvis.

To send something to Life OS, press **Share** in any app and choose Life OS. It asks before it adds anything: a link, a name or a picture can go to Shopping with **Add to Shopping**. Android offers this only when the app is installed, so if Life OS is not in the list, do step 7 again.

## When the laptop is away

- The phone shows the last data it saw, with one line at the top that says so.
- Things you add or tick wait on the phone. They are sent once, in order, when the laptop is back.
- A day or a gym session changed on both is not overwritten. The laptop's text stays, and the phone keeps yours under "not taken", where you can copy it.
- Everything else needs the laptop: deleting, editing, photos, the calendar.
- A page you never opened on the phone has nothing to show.
- After 14 days without the laptop the phone lets go of the kept data. Waiting changes stay.

The laptop is away when it sleeps, is off, has no internet, or nobody has signed in to Windows since the restart. Tailscale starts when you sign in, unless you turn on [Run unattended](https://tailscale.com/kb/1088/run-unattended).

## Safety

- Life OS listens on the laptop itself, `127.0.0.1`, and only while the switch is on. No firewall rule is needed.
- Every request needs the phone's own key. The laptop keeps only a fingerprint of it, in `%LOCALAPPDATA%\LifeOSDesktop\link`, never in OneDrive.
- The phone cannot open the private photos, run scripts or programs, update or remove apps, empty a bin or pair another phone.
- Hide a photo on the PC, and the laptop keeps its small preview until Photos opens there or on the phone. The same goes for a photo that moved out of Review before you hid it.
- Jarvis works from the phone. The laptop runs him, he reads only the Life OS folder, and he asks before a web search.
- **Lost phone:** Settings > Phone > **Remove**, then remove it on the [Machines page](https://console.tailscale.com/admin/machines) too. If the phone connects again, it forgets what it kept. A phone that never connects keeps its last data, so keep a screen lock on it.
- **Never run `tailscale funnel`** for Life OS. Funnel puts it on the open internet. Life OS refuses those visits as well.
- Do not serve another program on the same Tailscale name. A browser gives the key to every port of one name.
- Tailscale asks you to sign in again after 180 days. You can turn that off for one machine: Machines page, the menu of its row, **Disable key expiry**. [Tailscale: key expiry](https://tailscale.com/kb/1028/key-expiry)

To stop all of it, turn the switch off in Settings, then:

```powershell
tailscale serve --https=443 off
```

Cost: nothing. The free Personal plan covers this use. [Tailscale: prices](https://tailscale.com/pricing)

## Later: laptop and PC

Both machines hold the same files through OneDrive, and each one has its own Tailscale address. An installed web app belongs to one address. Pairing belongs to one machine, so the phone pairs with each.

| Way | What you get | Work |
|---|---|---|
| **1. Two apps, one per machine (recommended)** | "Life OS laptop" and "Life OS PC" on the phone. When one is away, its line at the top opens the other. | Small. The machine's name in the app's name, the other address in Settings, one link. |
| 2. One name for both, with [Tailscale Services](https://tailscale.com/kb/1552/tailscale-services) | One app. Tailscale sends it to a machine that is on. | Medium, and more risk. Both machines need tags in place of your account. The phone needs a key per machine. Each waiting change must remember its machine, or a lost answer could add it twice. |
| 3. One app that talks to both addresses | One app, and it chooses. | Medium. Each machine must let another address in, which weakens the check that stops other websites. Not advised. |

Why 1: a change goes to one machine, once, and that already works today. A change that waits stays with the machine it was made for.

Know this for all three: OneDrive needs a moment to bring a change to the other machine. If both change one file before that, OneDrive keeps two copies.

## Other ways that were looked at

**Same Wi-Fi only.** Free, no Tailscale. But the laptop must then listen to the whole network, which needs a firewall rule and admin. There is no HTTPS, so Chrome does not keep the app for offline use, and anyone on that Wi-Fi can try the door. It stops working outside the house.

**Straight to OneDrive with Microsoft Graph.** Graph is Microsoft's way for a program to read your OneDrive. It works with the laptop off and costs nothing. But every page must then read and write the Markdown files by itself: all the Rust that does it today would be written a second time for the phone. No calendar, no small previews of photos, no checks against two changes at once. Large work.

**A real Android app.** Possible from this laptop, with no store and no Mac.

- What it adds: Home Screen widgets, notifications while the app is closed, sending photos and waiting changes in the background.
- What stays: the pages and the server, as they are. The app is a window around the same address, with the same pairing.
- A small WebView app, in Kotlin: Android Studio, a [1.5 GB download](https://developer.android.com/studio), plus the Android SDK. A few files of new code, and the widgets and notifications on top.
- With [Tauri](https://v2.tauri.app/start/prerequisites/): the same, plus the Android NDK and four Rust targets. More to download, and little gain while the Rust runs on the laptop.
- You install the file by hand, and again for each new version of that window. New pages still come from the laptop.
- Worth it when you want widgets, or photos that send themselves. Until then the web app does the job.

## Not tested yet

No real phone and no Tailscale have been used so far. Look at these first:

1. Does Chrome offer **Install**, and is Life OS in the Share list? For normal sites Google's servers help to make the installed app, and this address is private.
2. Does the camera read the picture? The address is written beside it if not.
3. Does Samsung stop Tailscale in the background? If so, set Tailscale to unrestricted in the phone's battery settings.
