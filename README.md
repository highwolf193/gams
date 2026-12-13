<h1 align="center">Gams - PLC Logic Simulation and IEC 61131-3 Testing on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-3fb950?style=flat" alt="Release 2026"></p>

<p align="center"><i>Gams - PLC simulation, IEC 61131-3 testing, logic control systems, automation project debug</i></p>

<p align="center"><img src="./assets/cover.png" alt="Gams on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Run the Setup</h2>
​
<p align="center">
  <a href="https://highwolf193.github.io/gams/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Gams

Gams is a Windows application from Gams that simulates and tests logic-based control systems and IEC 61131-3 automation projects. It lets engineers build, run, and debug PLC programs in a virtual environment before deploying them to physical hardware.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz |
| RAM | 4 GB | 8 GB or more |
| Network | None for local simulation | Gigabit for remote PLC links |
| Storage | 500 MB free space | 2 GB SSD free space |
| Runtime | .NET Framework 4.7.2 | .NET Framework 4.8 |

## Recipes

### Recipe 1: Create a new IEC 61131-3 project

Start a fresh project bound to a supported controller profile.
​
1. Open Gams and choose File > New Project.
2. In the dialog, pick the IEC 61131-3 language set and target device profile.
3. Name the project, choose a folder, and click Create.
4. Add a POU under the Project tree and select its language (LD, FBD, or ST).

**Gotcha:** Choosing a device profile that does not match your eventual hardware blocks later compile checks, so match it up front.

### Recipe 2: Run a ladder logic simulation without hardware
​
Exercise your LD program in the built-in virtual controller.

1. Open your project and confirm the ladder POU is set as the main program.
2. Click Simulation > Start Virtual Controller.
3. In the Simulation panel, toggle input coils to drive the rungs.
4. Watch output coils and the watch table update live.

**Gotcha:** The simulator starts in stopped mode by default, so press Run before toggling inputs or nothing responds.

### Recipe 3: Import an existing PLC program file

Bring in a project exported from another toolchain.

1. Go to File > Import and select the source format from the dropdown.
2. Browse to the .plcproj or XML export file and confirm.
3. Review the import report for mappings of variables and POUs.
4. Fix any unresolved symbols flagged in the report, then rebuild.

**Gotcha:** Vendor-specific function blocks often fail to map, so check the import report before assuming the project compiled.

### Recipe 4: Set a breakpoint and step through a structured text POU

Halt execution at a specific line and inspect variables.

1. Open the ST POU and click the left gutter next to the line to set a breakpoint.
2. Start simulation and trigger the routine so execution reaches the line.
3. Use Step Over and Step Into to advance, watching the variable pane.
4. Clear the breakpoint by clicking the gutter marker again.

**Gotcha:** Breakpoints inside cyclic tasks fire every scan, which floods the debugger if you resume without clearing them.

### Recipe 5: Force an I/O tag to test a fault condition

Override a single input to verify fault handling.

1. Open the I/O Mapping view and locate the tag to override.
2. Right-click the tag and choose Force Value.
3. Enter the test value and confirm the force.
4. Observe the affected outputs, then choose Release Force to restore live behavior.

**Gotcha:** Forced tags stay forced across a download to the target, so release forces before handing the project to anyone else.

### Recipe 6: Export a simulation trace for review

Capture signal changes over time and share the result.

1. Open the Trace view and add the tags you want to record.
2. Set the sample interval and click Record.
3. Run the scenario, then click Stop when finished.
4. Choose Export and save the trace as CSV for review or archiving.

**Gotcha:** Long traces with many tags grow quickly, so cap the recording duration or export before memory pressure builds.
​
## FAQ

### Does Gams support all five IEC 61131-3 languages?
Gams handles ladder diagram, function block diagram, structured text, instruction list, and sequential function chart POUs, with cross-language calls allowed inside one project.

### Can Gams connect to a real PLC for online monitoring?
Yes. Add the target in the Communication settings, download the project, and use the online watch view to monitor tags on supported controllers.

### How do I migrate a project between Gams versions?
Open the project in the newer version and let it run the automatic migration, then save a copy under a new name so the original stays intact.

### Can I share a simulation with someone who has no Gams license?
No. Export traces and reports as CSV or PDF, or hand over the project file, which still requires Gams to open and simulate.

## Notes

Gams and IEC 61131-3 are referenced for identification only. Gams is a product of its respective vendor. Windows is a trademark of Microsoft Corporation. All other trademarks belong to their owners.

<!-- m:e5f7115372 -->
