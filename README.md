# Solis

Solis is a fast, clean Minecraft launcher and client: sign in with your Microsoft account, pick a version, and play.
Mods, resource packs and shaders from Modrinth can be added right from the launcher.

## Credits and licence

Solis's launcher is a modified version of **OneLauncher / OneClient** by Polyfrost and contributors
(https://github.com/Polyfrost/OneLauncher), used under the **GNU General Public License, version 3 only**.
See [LICENSE](LICENSE), [ATTRIBUTION.md](ATTRIBUTION.md) and [SOLIS-NOTICE.md](SOLIS-NOTICE.md).
Polyfrost's logos and images are not used. Solis is not made by or affiliated with Polyfrost, Mojang or Microsoft.

## Building

Needs Rust 1.97 or newer.

```sh
cargo build -p oneclient_app --release
```

Build-time settings (all optional, empty = that feature is off):
`SOLIS_MSA_CLIENT_ID` (Solis's Microsoft app ID for sign-in), `SOLIS_CURSEFORGE_API_KEY`, `SOLIS_DISCORD_CLIENT_ID`,
`SOLIS_SENTRY_DSN`.