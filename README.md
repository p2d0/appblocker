# AppBlocker

A lightweight window blocker for Hyprland that overlays restricted windows with a blocking screen. It supports regex-based window matching (by class or title), multi-monitor setups, and time-based access control.

## Features

- **Regex Matching:** Block windows based on their `class` or `title` using regex patterns.
- **Multi-Monitor Support:** Automatically detects which monitor a window is on and correctly overlays it.
- **Time-Based Blocking:** Define "allowed" time windows where apps can be accessed (e.g., allow Discord only from 18:00 to 19:00).
- **Hyprland Native:** Uses Hyprland's socket-based event listener for real-time tracking.
- **Low Resource Usage:** Written in Rust with a GTK4 Layer Shell overlay.

## Installation

### Prerequisites

- A running [Hyprland](https://hyprland.org/) session.
- Rust toolchain (`cargo`).
- GTK4 libraries.

### Build

```bash
cargo build --release
```

## Nix

### Run directly
```bash
nix run github:patriot720/appblocker
```

### NixOS / Home Manager
Add the flake to your inputs and enable the service:

```nix
{
  inputs.appblocker.url = "github:patriot720/appblocker";

  outputs = { nixpkgs, appblocker, ... }: {
    nixosConfigurations.my-machine = nixpkgs.lib.nixosSystem {
      modules = [
        appblocker.nixosModules.default
        {
          services.appblocker.enable = true;
        }
      ];
    };
  };
}
```

## Configuration

The configuration file is located at `~/.config/appblocker/config.toml`. It is automatically created with a template on the first run.

### Rule Syntax

A rule consists of a `class` or `title` (regex) and an optional time range.

```toml
# Example Config

[[rules]]
class = "discord"
# Always blocks Discord

[[rules]]
title = "(?i)Ateo"
start_time = "18:00"
end_time = "19:00"
# Blocks windows with "Ateo" in the title, EXCEPT between 18:00 and 19:00
```

### Time Ranges
- Times are in `HH:MM` format (24-hour clock).
- If `start_time` and `end_time` are provided, the app is **allowed** during that range and **blocked** at all other times.
- Supports overnight ranges (e.g., `start_time = "22:00"`, `end_time = "06:00"`).

## How it Works

1. **Tracker:** Listens to Hyprland events to track the active window and its position/size.
2. **Overlay:** When a restricted window is detected, a GTK4 Layer Shell window is spawned and positioned exactly over the target window.
3. **Window Rules:** On startup, the app automatically creates `~/.config/hypr/conf.d/appblocker-windowrules.conf` to ensure the overlay behaves correctly (no focus, floating, no animations).

## License

GPL-3.0
