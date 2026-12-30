# Moonshine Render material priority

Build the classic runtime with `cargo build --locked --release -p larp`. Install
`target/release/tequila.exe` as `moonshine-demand.exe` next to the Render launcher.
The launcher selects one profile with its first argument.

| Argument | Output | Material priority |
| --- | --- | --- |
| none | 1280x720 | on |
| `--baseline` | 1280x720 | off |
| `--900p` | 1600x900 | on |
| `--1080p` | 1920x1080 | on |
| `--low-vram` | 1280x720 | on |
| `--check` | no gameplay | installation check |

All gameplay profiles retain the 4608 MB card and 1280 MB streaming targets.
Those are advisory. The Windows budget can be smaller.

`LARP_MOONSHINE_PERCEPTUAL=1` enables the policy. The shader translator
recognizes selected named pixel passes for skin (-0.75 mip), pedestrian
textures (-0.5), vehicles (-0.625), hair and water surface resolve (-0.375).
It shifts filtered 2D samples and gradients toward sharper resident mips.
It leaves explicit levels, comparisons, gathers and unknown names alone.
A pass can contain several materials. This does not detect individual
faces or improve geometry, hair strand counts or reflection resolution.

Distance alone never promotes a texture. The two-level reduction stays
active even before pressure rises. Draw distance is 60% (40% with
`--low-vram`). At the 4608 MiB target the 1408 MiB copy reserve lowers
the admission threshold for eligible GPU copies from about 3174 to
2304 MiB of total usage. This can increase system memory traffic.
It does not evict existing allocations or guarantee a particular saving.

Compare the default and baseline using the same save, weather, camera
and route after warm-up. Check hair edges, facial detail, car decals,
water shimmer, the F9 memory display and the log's frame times. A
sharper bias may cause aliasing or have no effect on single-mip images.
