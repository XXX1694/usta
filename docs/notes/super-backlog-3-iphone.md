## Changelog

- An iPhone on a cable shows its screen in Preview once you choose it: a slow live picture, only to look at. A press on the camera keeps a picture in full size. macOS asks for the camera the first time, because to it the screen of an iPhone is one.
- Over Wi-Fi, without that permission or with a locked iPhone, Preview says why there is no picture. Run and the log work all the same.

## Progress

- **Б-82.** `ade-devices/src/phones/screen`. The capture is a process of its own, `Usta --iphone-screen <udid> <name>`, like the one of the simulator: it sets `kCMIOHardwarePropertyAllowScreenCaptureDevices`, asks for the camera, waits for the `.muxed` `AVCaptureDevice` of this phone and sends whole pictures through its pipe. Not over a shared surface: at eight pictures a second a pipe is enough, and the same way runs on Linux with a pretended helper. A fall of the helper is a sentence and a new start after 1, 3 and 10 seconds; after the fourth fall in a minute only `Restart` tries again.
- The rate: at most 8 pictures a second in view, one a second in the background, and only when the picture changed. While nobody looks the capture session is stopped, not slowed down.
- The phone is found by its UDID without dashes, else by its name when only one screen has it. With no match nothing is shown: the screen of a wrong phone would be worse.
- A still asks the helper for a picture taken after the press, in the size the capture gives, and goes to `captures/<session>` as `…-still.png` with a step under the screen, like the pictures of the simulator.
- **The screen of an iPhone is for the person alone.** Which app stands in front cannot be asked over `devicectl`, so the fence of Б-79 (only the debug app of this project) cannot be held. Tools of an agent do not count this screen as a device to act on, `device_start` and `device_screenshot` refuse it. Whether an agent may see it is for the owner to decide.
- Over Wi-Fi the refusal comes before a process starts; with the cable in, the screen comes by itself. The phones are looked for afresh each time an iPhone is brought.
- The words of macOS about the camera name the iPhone now, in three languages.
- **Not proven on a phone (Б-87).** Everything ran with a pretended helper and painted pictures of 1179 by 2556; the code for the Mac was only type-checked. To look at first: that macOS asks for the camera in the name of Usta and with the new words; that the `.muxed` device appears for the helper, and how soon after a plug; that its `uniqueID` is the UDID or its name the name of the phone; that the pictures have the full size of the screen, also after a turn; that a locked iPhone gives the reason and comes back; what a phone does with its sound and its status bar meanwhile; that QuickTime beside it is no trouble; that the capture really stops when Preview is hidden.
- **Known.** After an answer of no in the settings macOS may want Usta to be started again. An iPhone chosen before a restart of Usta shows its screen after Run or a new choice, like an Android phone. A program in the terminal that asks for the camera shows the same words of macOS.

## Design

- A screen that is only looked at has no buttons of the device, no `Take over`, no cursor and no tip about touches. Its one act, the picture, is an icon in the strip of Preview, between `Point` and the board.
