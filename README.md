# fab

A **fab**ricator for building little hobby C projects. Really just meant for my personal needs -- I
build a lot of little one-off C programs, and I'm tired of writing a makefile every time -- not a
replacement for the many excellent, if complex, C and C++ build systems out there.

## Getting Started

Installation: `cargo install --git https://github.com/michaelhelvey/fab`

Quick start:

- Initialize a new project directory: `fab init <project-dir>`
- Build an existing project: `fab build <project-dir> --mode <mode> [--target <target>]`

`fab build` assumes a `fab.toml` file in the project directory. See the example under `./example`.

## Usage Concepts

`fab` builds a collection of source files (an "artifact") of a particular `type` e.g. ("executable"
or "static_library") with a given `mode` (e.g. "release" or "debug") for a particular `target` (e.g.
"macos" or "windows" or any other user-defined string).

Artifacts may have dependencies on each other, in which case `fab` will build them in order. `fab`
will automatically compare the timestamps on the source files to the timestamps on the associated
output files to re-build as few objects as required.

By default, all build artifacts are stored in the `./target/.build` directory. All executable and
other artifacts are stored at `./target/<mode>/<output-name>`.

Flags are computed by going down a priority list:

- Global flags are applied first (top-level `cflags` and `ldflags`)
- Next, mode specific flags (`cflags` and `ldflags` tied to `mode.debug` etc.)
- Next, target specific flags
- Output specific flags

Flags lower down in the list will override flags higher in the list. Naturally, this allows you to
do stupid things, like putting "-g" in your output flags, thus overriding your mode flags. Don't be
stupid. Or do, see if I care.

For more information, see the example project in `./example`.

## Syntax

Note that within arguments, globs and environment variables are expanded. So if you write
`src = ["$INPUT_DIR/**/*.c"]`, `fab` will attempt to find the value of "INPUT_DIR" in the
environment, and then expand the glob. If either of these things fails, it will exit with an error
message. If you have dollar signs in your directory names, fuck you (with all due respect), escaping
is not supported.

## What about <feature>?

I probably don't need it, and so didn't support it. This is just a toy build system for my toy
projects, not a cmake replacement.

## License

GPL
