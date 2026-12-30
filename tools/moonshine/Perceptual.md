# Moonshine Render material priority

Build the classic runtime with `cargo build --locked --release -p larp`. Install
`target/release/tequila.exe` as `moonshine-demand.exe` next to the Render launcher.
The launcher selects one profile with its first argument.

| Argument | Output | Material priority |
| --- | --- | --- |
| none | 1600x900 | on |
| `--baseline` | 1600x900 | off |
| `--1080p` | 1920x1080 | on |
| `--low-vram` | 1280x720 | off |
| `--check` | no gameplay | installation check |

All gameplay profiles retain the 4608 MB card and 1280 MB streaming targets.
Those are advisory. The Windows budget can be smaller.

`LARP_MOONSHINE_PERCEPTUAL=1` enables the policy. The shader translator
recognizes selected named pixel passes for skin/pedestrians and vehicle
liveries (-0.5 mip), hair strands and water surface resolve (-0.25 mip).
It shifts filtered 2D samples and gradients toward sharper resident mips.
It leaves explicit levels, comparisons, gathers and unknown names alone.
A pass can contain several materials. This does not detect individual
faces or improve geometry, hair strand counts or reflection resolution.

At zero streaming pressure the closest band may request one mip finer
than the two-level reduction. The distance hook has no material ID, so
this covers all nearby textures. At pressure level 1 or higher the
normal reductions resume on the next band evaluation.

Compare the default and baseline using the same save, weather, camera
and route after warm-up. Check hair edges, facial detail, car decals,
water shimmer, the F9 memory display and the log's frame times. A
sharper bias may cause aliasing or have no effect on single-mip images.
