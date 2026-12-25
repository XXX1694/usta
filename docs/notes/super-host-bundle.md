## Progress

- 2026-12-25. **Usta.app carries `usta-host`** in `Contents/MacOS`, beside the program that starts it. It is signed first, under the name `usta-host`, with the hardened runtime and without entitlements: a signed host lets only programs of the same team and of the names `dev.usta.app` and `usta-host` speak to it. `image.sh` asks the host in the finished image for its version. Notarization goes with the app.
