<h1 align="center">Vensim - Stock and Flow Modeling Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-8957e5?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Vensim - stock-and-flow modeling, causal loop diagrams, sensitivity simulation, system dynamics</i></p>

<p align="center"><img src="./assets/cover.png" alt="Vensim on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Get It for Windows 10/11</h2>

<p align="center">
  <a href="https://firecommithawk07.github.io/vensim/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Vensim

Vensim is a system dynamics modeling environment from Ventana Systems for building stock-and-flow models, drawing causal loop diagrams, and running simulations. It is used by analysts, students, and researchers on Windows to test feedback structures, policy scenarios, and sensitivity behavior across time.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1.5 GHz dual-core | 2.5 GHz quad-core or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | DirectX 10 capable | DirectX 12 capable |
| Storage | 500 MB free | 2 GB free SSD |
| Model scale | Models under 100 variables | Models with synthesim and large arrays |

## Recipes

### Recipe N: Build a stock-and-flow model from a causal loop sketch

Turn a feedback sketch into a runnable stock-and-flow structure.

1. Open File > New Model and pick a time bounds unit such as Months.
2. Draw a stock with the Level tool, then add flows with the Rate tool.
3. Use the Arrow tool to connect flows to the stock and add auxiliary variables.
4. Click Equation Editor or press Ctrl+E to define each variable's formula.

**Gotcha:** Unconnected flows left dangling will throw an equation error until you wire both ends to the stock.

### Recipe N: Simulate a model and read the output graph

Run the model and inspect resulting behavior over the time axis.

1. Set the run name in the toolbar field, for example Baseline.
2. Choose Model > Simulate and wait for the compute bar to finish.
3. Open the Graph tool and double-click variables to plot them.
4. Use the Causes Tree or Causes Strip to inspect driving variables.

**Gotcha:** Saving a run under an existing name overwrites it silently, so rename before re-running.
​
### Recipe N: Run a sensitivity analysis across a parameter range

Sweep one constant over several values and compare result curves.

1. Open Model > Settings and confirm the time base.
2. Launch Tools > Synthesim, then choose Sensitivity from the toolbar.
3. Pick the constant, set the min, max, and step count in the dialog.
4. Run and switch output to a comparative graph by control variable.

**Gotcha:** Sensitivity only sweeps constants (not data or lookup variables), so convert the target into a constant first.

### Recipe N: Compare multiple runs on one graph

Overlay several saved runs to see the effect of a policy change.

1. Run the baseline scenario and leave it saved in the run list.
2. Change the equation, then run again under a new name like PolicyA.
3. Open Graph and use the Run selector to tick both runs.
4. Right-click the graph to pin it for side-by-side reading.

**Gotcha:** Graphs remember the run selected at save time and may reopen with only one run visible.

### Recipe N: Import time-series data for a lookup or driver

Feed external data into the model through a lookup table.

1. Prepare the data as a two-column CSV with time and value.
2. Use Model > Import Data or paste into the Table tool under the lookup.
3. Set the lookup's x-min and x-max to match the data range.
4. Reference the lookup from the equation with the LOOKUP function.

**Gotcha:** Values outside the lookup range are clamped at the endpoint, not extrapolated, so widen x bounds first.
​
### Recipe N: Export results to a spreadsheet

Move simulation output into Excel or CSV for reporting.

1. Run and save the model as usual.
2. Choose File > Export Dataset and select the run to export.
3. Tick the variables you want and set the output as CSV or tab-delimited.
4. Open the file in Excel to build your own tables.

**Gotcha:** Exports follow time-step granularity, so set a finer SAVEPER before the final run if you need dense rows.

## FAQ

### Can I open a model built in Vensim PLE in the full Vensim release?

Model files use the .mdl format across editions, so a PLE model normally opens in a licensed release, though advanced PLE limits on variables and functions no longer apply after opening.

### Does Vensim track units on model variables?

Yes. Each variable carries a units string and the equation editor checks dimensional consistency, flagging mismatches during a model check.

### Can I run Vensim without a graphical desk session?

Vensim includes a command-line mode and a DLL interface for batch simulation, so models can be run headless from scripts and scheduling tools.
​
### Where does Vensim keep its run files?

Runs are saved as .vdf datasets alongside the model by default, and the run name in the toolbar controls which .vdf gets written.

## Notes

Vensim and Ventana Systems are trademarks of Ventana Systems, Inc. This page describes the Windows desktop release. Feature availability, licensing terms, and edition limits are defined by the vendor.

<!-- m:2df84ecbbe -->
