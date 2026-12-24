# Third-party notices

## ASCII-Blackhole

- Project: https://github.com/Officialletai/ASCII-Blackhole
- Author: Tai Le
- License: MIT
- Reference areas: Schwarzschild black-hole silhouette, direct and gravitationally lensed accretion-disk intersections, Doppler-brightened disk shading, differential disk shear, and ASCII luminance mapping.

NEXUS uses this project as a technical reference for an independently written Rust/WGSL renderer adapted to NEXUS's character-grid and GPU-compute architecture. The upstream Python/Pygame application, WebGL application, and image assets are not bundled in NEXUS.

The upstream project is distributed under the MIT License:

Copyright (c) 2026 Tai Le

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.


## ASCII Black Hole (FpvPrince)

- Project: https://github.com/FpvPrince/ascii-black-hole
- Author: FpvPrince
- License: MIT
- Reference areas: Schwarzschild ray integration, precomputed light paths, rotating turbulent accretion gas, Doppler beaming, thermal colour mapping, and multi-sample ASCII glyph matching.

NEXUS contains an independently written Rust/WGSL implementation adapted to its GPU-compute renderer. The upstream Python renderer, cinematic video renderer, and media assets are not bundled.

The upstream project is distributed under the MIT License:

MIT License

Copyright (c) 2026 FpvPrince

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

## font8x8 Basic Latin bitmap glyphs

- Source: https://github.com/dhepper/font8x8/blob/master/font8x8_basic.h
- Author: Daniel Hepper; underlying bitmap font is based on public-domain IBM VGA font data.
- License: Public domain.

The 95 printable Basic Latin glyph bitmaps in `src/animations/ton618_font.rs` are public-domain data and are used to generate TON 618's dedicated glyph atlas and shape signatures.
