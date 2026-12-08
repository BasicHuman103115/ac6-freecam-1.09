# Credits and notices

## Original mod

This repository is a port of
[vswarte/ac6-freecam](https://github.com/vswarte/ac6-freecam) v0.0.3, which
targeted ARMORED CORE VI 1.06.1. The original repository is archived and does
not include a license file. The original code and attribution are retained
here.

## Camera movement

The render-camera interception method, AOB patterns and camera struct layout
are derived from
[ghostinthecamera/IGCS-GITC](https://github.com/ghostinthecamera/IGCS-GITC),
specifically `Cameras/Armored Core 6`.

That project is based on Frans Bouma's
[InjectableGenericCameraSystem](https://github.com/FransBouma/InjectableGenericCameraSystem)
and is distributed under the BSD 2-Clause license. The relevant source files
are available in the IGCS-GITC repository.

## This port

The Rust port, 1.09 addresses and the free-camera input implementation were
written for this project. Because the upstream ac6-freecam repository does not
state a license, this repository does not grant an open-source license for the
upstream code. Treat it as a derivative work with the original attribution
preserved. Contact the original authors before redistributing the upstream
code or using it commercially.

The IGCS-derived portions remain subject to the BSD 2-Clause license. See
`docs/PORTING-1.09.md` for the implementation notes.
