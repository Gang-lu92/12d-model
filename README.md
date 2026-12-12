<h1 align="center">12d Model - Civil Design and Survey Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-f59e0b?style=flat&labelColor=555" alt="Version v1.0"></p>

<p align="center"><i>12d Model - terrain modeling, road design, drainage design, survey processing</i></p>

<p align="center"><img src="./assets/cover.png" alt="12d Model on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Launch the Installer</h2>

<p align="center">
  <a href="https://gang-lu92.github.io/12d-model/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About 12d Model

12d Model is a civil engineering and surveying design suite from 12d Solutions, used for terrain modeling, road and drainage design, and survey data processing on Windows workstations.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core 2.5 GHz | Hexa-core 3.5 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 capable, 1 GB VRAM | Discrete GPU, 4 GB VRAM |
| Storage | 20 GB free space | SSD with 50 GB free space |
| Project data | Local project folder | Network share with write access for multi-user projects |

## Recipes

### Recipe 1: Build a terrain model from survey points

Create a TIN surface from surveyed spot levels for volume and contour work.

1. Open the project and choose File > Import to bring in the survey points (CSV, LandXML, or 12d ASCII).
2. Go to Terrain > Create TIN and select the point model or model containing the survey strings.
3. Set the triangulation options (breaklines, exclusion zones) and click Create.
4. Use View > Contours to check the generated surface against known levels.

**Gotcha:** Breaklines must be in a separate model from the raw points, or the TIN will triangulate across them.

### Recipe 2: Design a road vertical alignment

Fit a vertical alignment through a series of grade changes and check it against design standards.

1. Open the road design project and go to Roads > Vertical Design.
2. Pick the horizontal alignment and enter IP chainages with grades or levels in the vertical editor.
3. Apply a vertical curve at each IP and check K values against the design standard.
4. Use the profile viewer to confirm the alignment sits above the terrain clearance limits.

**Gotcha:** Changing the horizontal alignment chainage after the vertical is set will not automatically shift the vertical IPs.

### Recipe 3: Lay out a drainage network

Place pits and pipes on the terrain and generate a drainage model for hydraulic checks.

1. Go to Drainage > Pits and place pits on the terrain model at the required locations.
2. Use Drainage > Pipes to connect pits and set invert levels and pipe sizes.
3. Run Drainage > Analysis to check grades, cover, and capacity against the design criteria.
4. Export the network to the required format for hydraulic modeling.

**Gotcha:** Pit invert levels default from the terrain, so reapply the set levels after any terrain update.

### Recipe 4: Process a survey field file

Convert a raw field file into a reduced survey model with strings and points.

1. Open the survey project and go to Survey > Reduce Field File.
2. Select the raw file and confirm the instrument and coding convention.
3. Map the field codes to 12d string names and attributes in the code table.
4. Run the reduction and inspect the resulting model for coding errors.

**Gotcha:** Unknown field codes are dropped silently unless a mapping exists in the code table.

### Recipe 5: Calculate earthworks volumes between two surfaces

Compare an existing terrain against a design surface to produce cut and fill quantities.
​
1. Open the project and go to Volumes > Surface to Surface.
2. Select the existing and design terrain models as the two surfaces.
3. Set the calculation method and the boundary model for the volume extent.
4. Review the volume report and export it as CSV for the quantity schedule.

**Gotcha:** Surfaces must overlap fully within the boundary model, or edge triangles will be excluded from the total.

### Recipe 6: Set up a multi-user project on a network share

Configure a shared project so several designers can work in the same model set.

1. Create the project folder on the network share and confirm write access for all users.
2. Open 12d Model and point the project location to the shared folder.
3. Set user-specific working directories for local temp and plot files.
4. Test with two users opening the same project and editing separate models.

**Gotcha:** Two users editing the same model at once will cause a write conflict, so split work by model.

## FAQ
​
### How does 12d Model handle large survey datasets?

12d Model loads survey and terrain data by model, so keeping raw points in dedicated models keeps memory use manageable on large jobs.

### Can I exchange data with AutoCAD and Civil 3D?

Yes. 12d Model imports and exports DWG, DXF, and LandXML, which covers most civil and survey exchange workflows.

### What file format does 12d Model use for its projects?

A project is a folder structure of 12d binary model files with supporting data files, not a single container file.

### Does 12d Model support macro scripting?

Yes. 12d Model includes a macro language and a 12d Model API for automating repeated design and drafting tasks.

## Notes

12d Model is a trademark of 12d Solutions Pty Ltd. Windows is a trademark of Microsoft Corporation. This page is an independent reference for the Windows version and is not affiliated with 12d Solutions.

<!-- m:f38b2ee4ff -->
