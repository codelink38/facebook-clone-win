<h1 align="center">Facebook Clone - Social Networking Client on Windows 10/11</h1>

<p align="center"><i>A desktop social networking client that renders a news feed, friend request queue, post likes, and comment threads inside a native Windows window. The build stores its session and cache locally and connects to a configured social backend over HTTPS.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-2ea44f?style=flat" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Facebook Clone on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://codelink38.github.io/facebook-clone-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

Facebook Clone is a Windows desktop application that reproduces the core surfaces of a social network: a chronological news feed, a friend request inbox, per-post like toggles, and threaded comments. The client runs as a single window with a tray companion and persists its session token so the feed reloads in the same state after a restart.

The Windows build writes its configuration under the per-user AppData folders and registers a tray icon that controls feed refresh and notification popups. The product pre-configures the endpoint URL, cache TTL, and notification polling interval; the user chooses their display name, profile avatar, and which notification categories to enable.

## Capabilities

* Polls the configured backend on a timer and repaints the news feed without requiring a manual refresh.
* Sends friend requests, accepts or rejects inbound requests, and updates the request counter in the taskbar overlay badge.
* Toggles a like on a post and writes the change through to the backend on the next sync cycle.
* Renders comment threads under each post with nested reply indentation and collapse state stored per user.
* Registers a system tray icon with menu items for refresh now, pause notifications, and open log folder.
* Caches media attachments under %LOCALAPPDATA% so repeated feed scrolls avoid re-downloading images.
* Exposes a settings panel that reads and writes a JSON config file and applies changes without a restart.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 1809 | Windows 11 22H2 |
| CPU | Dual-core 2.0 GHz | Quad-core 2.4 GHz |
| RAM | 4 GB | 8 GB |
| Network | 5 Mbps with TLS 1.2 | 25 Mbps with TLS 1.3 |
| Storage | 500 MB free | 2 GB free on SSD |
| Backend | Reachable HTTPS endpoint | Endpoint with WebSocket feed push |

## Backend Comparison

| Backend mode | Feed refresh | Notification latency | Local cache | Best for |
|---|---|---|---|---|
| Polling (default) | Every 60 s | 60 s | 250 MB | Single-user installs behind restrictive firewalls |
| Polling fast | Every 15 s | 15 s | 400 MB | Active feed monitoring on stable networks |
| WebSocket push | Event driven | Under 2 s | 600 MB | Shared installs where latency matters |
| Offline replay | Manual only | None | 250 MB | Reading a cached feed without a live connection |

Pick polling when the network blocks long-lived connections, WebSocket push when the backend supports it and the user wants near-real-time updates, and offline replay when the machine is frequently disconnected.

## Configuration Reference

Paths are relative to the current Windows user profile unless noted.

| Path | Purpose |
|---|---|
| %APPDATA%\FacebookClone\config.json | Endpoint URL, refresh interval, and notification category flags |
| %LOCALAPPDATA%\FacebookClone\Cache\ | Cached feed pages, avatars, and media attachments |
| %LOCALAPPDATA%\FacebookClone\Logs\ | Rolling client logs written by the sync and render loops |
| %LOCALAPPDATA%\FacebookClone\Session\ | Encrypted session token and last feed cursor |
| %PROGRAMDATA%\FacebookClone\plugins\ | Optional plugin DLLs loaded at startup for all users |
| %APPDATA%\FacebookClone\themes\ | User-installed theme files applied to the feed and comment panes |

## Everyday Usage

* Launch the tray icon and pick refresh interval under Settings, then confirm the feed reloads within one cycle.
* Open the friend request inbox from the sidebar and accept or reject each request, which updates the overlay badge count.
* Click the like control on a post and wait for the sync indicator to clear before closing the window.
* Open a comment thread, expand replies, and let the collapse state persist across restarts via the session file.

## FAQ

### Does the client work against any social backend or only a specific one?

The client targets a configured HTTPS endpoint set in config.json. It expects the backend to expose feed, friend request, like, and comment routes in the documented shape, so a non-matching backend will return parse errors in the log folder.

### What happens to queued likes and comments if the network drops?

Pending like and comment writes are appended to a queue file under %LOCALAPPDATA%\FacebookClone\Cache and retried on the next successful sync cycle. The queue survives restarts and is flushed in order.

### Can I run more than one profile on the same Windows account?

Each Windows user account gets its own AppData tree and its own session token, so profiles are separated by user account rather than by in-app switching. Running two copies under one account shares the same session file.

### How do I move the cache to a different drive?

Close the client, move the Cache directory, and create a directory junction at the original path using mklink /J. The client resolves the junction on startup and continues writing through it.

## Notes

Facebook is a trademark of Meta Platforms, Inc. This project is an independent client and is not affiliated with or endorsed by Meta. Behaviour may differ between releases of the backend and the client.