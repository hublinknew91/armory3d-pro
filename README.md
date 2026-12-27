<h1 align="center">Armory3d Pro - Node-Based 3D Game Builder for Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-8957e5?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><i>Armory3d Pro - 3D game development, node logic, cross-platform export, Windows</i></p>

<p align="center"><img src="./assets/cover.png" alt="Armory3d Pro on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows 10/11 Download</h2>
​
<p align="center">
  <a href="https://hublinknew91.github.io/armory3d-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A freelance gameplay developer who has shipped small 3D titles and interactive installations for about three years in Armory3d Pro. Most work is level logic, prop interaction, and exporting builds for web and desktop clients.

## Opening question

> Q: What does a normal day in Armory3d Pro actually look like for you?

Most mornings start in the node tree, wiring up character controllers and trigger volumes before touching geometry. The Logic Nodes editor is where the day lives, and the live preview in the viewport means I catch a broken state machine in seconds instead of waiting on a compile.

## On the workflow
​
> Q: How do you kick off a new project?

I open the Armory project template, set the renderer path to Cycles or Eevee depending on target, then build the scene hierarchy in Blender before exporting. The Armory Project panel handles the export target, so I pick Windows or HTML5 early and keep that decision visible the whole way.

> Q: What happens in the middle of a long working session?

Lots of switching between the node graph and the scene. The Log Console stays docked, and I lean on the Armory Player hot-reload to test prefab changes without restarting. When a node misbehaves, the exported JavaScript in the build folder tells me more than the editor ever will.

> Q: And how do you finish and deliver?

I run the final export through the Armory Exporter with the target set per client, then strip unused assets from the blend before packing. The built output is small enough to zip and hand over, and I keep the project file so the client can reopen the nodes later.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Logic Nodes | worth learning early |
| Blender dependency | non-negotiable, embrace it |
| Cycles renderer | overkill for most game builds |
| HTML5 export | fine for demos, test on mobile |
| Node graph size | split into traits sooner |

## Closing question

> Q: What would you tell someone starting with Armory3d Pro today?

Turn on hot-reload for the Armory Player in your first session and leave it on. Testing in the editor window instead of a full rebuild changes how fast you learn what the nodes are doing. Adopt that habit from day one and the rest follows.

## Notes

Armory3d Pro is a product name and trademark of its respective owner. Blender is a trademark of the Blender Foundation. This interview is illustrative and reflects one practitioner's experience, not vendor documentation.

<!-- m:d58210c3b3 -->

