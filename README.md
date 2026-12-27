<h1 align="center">Hain Launcher Portable - Multi-Profile USB Game Launcher on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-6f42c1?style=flat" alt="Version 2026"></p>

<p align="center"><i>Hain Launcher Portable, portable game launcher, USB drive profiles, no-install launcher, Windows 10/11</i></p>

<p align="center"><img src="./assets/cover.png" alt="Hain Launcher Portable on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Download Button</h2>

<p align="center">
  <a href="https://fluxleaf.github.io/hain-launcher-portable/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## The user

A freelance QA tester who has carried Hain Launcher Portable on a keyring USB stick for about three years, running separate game builds and app profiles on client machines without touching their installs.
​
## Opening question

> Q: What does a normal working day with Hain Launcher Portable look like for you?

Most mornings I plug the stick into whatever machine the client handed me and open the profile switcher. Each client gets its own profile, so their saved configs, controller mappings and launch arguments stay separate. I pick the profile, hit launch, and I am testing within a minute. Nothing lands in Program Files.

## On the workflow

> Q: How do you start a new project or profile in Hain Launcher Portable?

I duplicate the closest existing profile in the profile manager and rename it after the client. That keeps the launch arguments and folder paths I already trust. Then I point the profile's working directory at the new build folder on the stick. Two minutes, no reconfiguring from scratch.

> Q: What does the middle of a session look like?

Lots of switching. I keep the profile switcher pinned and jump between two or three builds to compare behaviour. The portable paths resolve relative to the drive letter, and the launcher re-mounts them when I move the stick to another USB port. That matters when a test machine only has front ports free.

> Q: How do you wrap up and hand things off?

I export the session log from the launcher's log panel and drop it into the bug report. For handoff, I clone the profile folder onto a second stick so the client's tester opens exactly the same setup. No installer, no registry leftovers, nothing to uninstall when the contract ends.

## Hot takes
​
| Topic | Hot take |
|-------|----------|
| Profile count | Keep it under ten |
| Drive letters | Pin them, always |
| Sync tools | Overrated for this |
| Launch arguments | Worth learning early |
| Log panel | Best kept open |

## Closing question

> Q: What would you tell someone starting with Hain Launcher Portable today?

Name every profile after the project, not the game. That one habit saves you from launching the wrong build in front of a client. Also set the launcher to pin the drive letter on startup, because Windows shuffles letters when you swap USB ports.

## Notes

Hain Launcher Portable is a third-party utility. Windows is a trademark of Microsoft Corporation. Game and application names mentioned belong to their respective owners. Behaviour may differ between launcher versions and Windows builds.

<!-- m:8e8dd77a70 -->

