<h1 align="center">Keil Uvision - Embedded Firmware IDE on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-7e57c2?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><i>Keil Uvision - embedded IDE, Arm compiler toolchain, on-chip debugging, Cortex-M firmware</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Keil Uvision on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Launch the Installer</h2>

<p align="center">
  <a href="https://craftdarkred5987.github.io/keil-uvision/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Keil Uvision

Keil uVision is an integrated development environment from Arm for embedded firmware on Windows. It bundles the Arm C/C++ compiler, project management, and on-chip debugging for microcontroller targets, with device support drawn from CMSIS packs published by silicon vendors.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 3 GHz or faster |
| RAM | 4 GB | 16 GB |
| GPU or network | 1280x1024 display, no network needed after pack download | Second monitor, USB debug probe port |
| Storage | 8 GB free | 40 GB SSD for CMSIS packs and builds |
| Product-specific | CMSIS-DAP or vendor debug probe | J-Link or ULINKplus probe |
​
## Recipes

### Recipe 1: Create a new project from a vendor CMSIS pack

Start a blinky project for a specific Cortex-M part.

1. Open **Project > New uVision Project** and choose an empty folder.
2. In the **Select Device** dialog, pick your exact part number from the vendor tree.
3. Check **CMSIS > CORE** and the device startup component in **Manage Run-Time Environment**.
4. Add a `main.c` to the target in the Project pane and build with **F7**.

**Gotcha:** If the device tree is empty, install the vendor pack first via **Pack Installer**, otherwise the dialog offers only generic cores.

### Recipe 2: Configure target options for a debug session

Set up flash download and the debug adapter before the first run.

1. Open **Project > Options for Target** and go to the **Debug** tab.
2. Select your probe under the debugger drop-down (for example CMSIS-DAP or J-LINK).
3. Click **Settings**, confirm the SWD interface and the detected core IDCODE.
4. Switch to the **Utilities** tab and tick **Use Debug Driver** for flash download.

**Gotcha:** Wrong flash algorithm selected in **Settings > Flash Download** produces a verify failure at address 0x00000000 even when the probe connects fine.

### Recipe 3: Build and flash the firmware to the target

Compile and load the image without leaving the IDE.

1. Press **F7** to rebuild the active target and check the Build Output window.
2. Connect the probe and power the board.
3. Press **Ctrl+F5** to start a debug session and download the image.
4. Press **F5** to run, then stop with the **Stop** button before editing.

**Gotcha:** Leaving a debug session open locks the probe for other tools, so always stop the session before opening a second IDE instance.

### Recipe 4: Set a hardware breakpoint and inspect a peripheral register

Halt on a line and read live register state.

1. Enter a debug session with **Ctrl+F5**.
2. Click the gutter next to a source line to place a breakpoint.
3. Open **View > System Viewer** and pick the peripheral (for example GPIOA).
4. Resume with **F5** and read the register bits when execution halts.

**Gotcha:** Cortex-M parts expose only a small number of hardware breakpoints, so a project with many breakpoints silently drops the extras.

### Recipe 5: Add a second target for a different memory layout

Keep a debug and a release build in one project file.

1. Open **Project > Manage > Project Items** and go to the **Targets** tab.
2. Click **Add** to create a release target and set it as current.
3. In **Options for Target > C/C++**, raise the optimization level for that target.
4. Adjust the scatter file or IROM/IRAM settings in the **Target** tab, then build.

**Gotcha:** The active target is saved per project file, so a scripted build must pass the target name to the command line or it compiles the wrong variant.

### Recipe 6: Generate a hex output and inspect the map file

Produce the artifacts needed for production programming and size review.

1. Open **Options for Target > Output** and tick **Create HEX File**.
2. Tick **Browse Information** if you also want cross-reference listings.
3. Rebuild with **F7** and open the `.map` file listed in the Build Output window.
4. Check the **Image component sizes** summary at the end of the map file.

**Gotcha:** The `.hex` file lands in the output folder named after the target, not the project, so parallel targets share a folder unless you change the output path.

## FAQ

### Why does uVision show "Device not found" when I start a debug session?

The selected debug adapter in **Options for Target > Debug** does not match the connected probe, or the board is unpowered. Verify the probe setting and confirm power before retrying.

### Can I build a uVision project from the command line?

Yes. The `UV4.exe` executable accepts `-b` with a project file and target name for headless builds, which suits CI scripts on a build agent.

### How do I update the device support for a new microcontroller?

Open **Pack Installer**, find the vendor pack, and install or update it. Restart uVision so the new devices appear in the **Select Device** dialog.

### What is the difference between the MDK-ARM editions in uVision?

The editions differ in code size limits and included middleware. The compiler and debugger behave the same, but the linker enforces the edition's size cap on the final image.

## Notes

Keil and uVision are trademarks of Arm Limited. Cortex-M, CMSIS, and ULINK are Arm marks. Other product names, including J-Link, belong to their respective owners. Feature availability and device support depend on the installed MDK edition and CMSIS packs.

<!-- m:b245c70f8b -->

