# rtpx runtime loading (`dynload`)

rtpx binds a vendor trader API (`CThostFtdcTraderApi`) in one of two ways:

- **Static binding** (the default features, `ctp` / `atp`; behaviour as in rtpx 1.0.5): `build.rs` runs
  bindgen over the SDK bundled under `libs/` and the crate links that one library. One SDK per build.
- **Runtime loading** (`default-features = false`; module `rtp::dynload`): a vendor library is opened at
  run time with `dlopen`, its self-reported API version selects an adapter (vtable slots, entry points and
  struct layouts generated from that version's headers), and requests / callbacks go through that adapter.
  Several vendor libraries can be held in one process. Nothing is linked at build time.

The two ways share no Rust code. Runtime loading is an addition: none of the statically bound files
was moved or changed for it.

## What belongs to which way

| Owner | Contents |
|---|---|
| Static only | `src/binding.rs`, `src/common.rs`, `src/trader.rs`, `src/test.rs`; `src/ctp/generated/`, `src/atp/generated/` (written by `build.rs` with bindgen); `libs/` (bundled SDK: `include/`, `linux64/`, `misc/error.xml`, `version.txt`); `tests/`; `examples/`; the body of `build.rs`; the `static-bind` / `ctp` / `atp` / `xtp` / `channel` features and every optional dependency in `Cargo.toml` |
| Runtime loading only | `src/dynload/` (the module: hand-written code plus `generated/`); `dynload/` (everything else: this file, `adapters/`, `headers/`, `tools/`, `harness/`) |
| Shared | `Cargo.toml`, `build.rs` (returns at once when no SDK feature is enabled), `src/lib.rs`, `src/mod.rs` (module root), `README.md` |

The runtime-loading side reads no file under `libs/`: the headers it generates from are its own pinned
copies under `dynload/headers/`, so upgrading the bundled SDK never changes an existing adapter.

## Layout

```
src/dynload/                      the module rtp::dynload
  generated/<adapter>.rs          one adapter per manifest (generated)
  generated/mod.rs                the built-in adapter table, BUILTIN (generated)
  generated/types.rs              the unified vendor types (generated)
dynload/
  README.md                       this file
  adapters/<vendor>-<version>-<platform>.txt
                                  adapter manifests (one per vendor x version x platform)
  headers/<vendor>/<version>/<platform>/
                                  vendor headers, byte-for-byte, with SOURCE.txt (origin and md5)
  tools/gen_adapter.py            the generator (Python 3, standard library only)
  harness/                        development harness: package rtpx-dynload-harness (not published)
                                  and its tests
```

A manifest's `header_dir` is relative to the manifest's directory (`../headers/ctp/6.7.7/linux`).
Paths the generator writes into generated files are relative to the generated file's directory.

## Adding a vendor x version

Commands are run from the package root.

1. **Headers.** Copy the vendor's `ThostFtdcTraderApi.h`, `ThostFtdcUserApiDataType.h` and
   `ThostFtdcUserApiStruct.h`, unedited, to `dynload/headers/<vendor>/<version>/linux/`, with a
   `SOURCE.txt` naming their origin, the target library and the md5 of each header.
2. **Manifest.** Write `dynload/adapters/<vendor>-<version>-linux.txt` (keys: see the generator's
   docstring): `header_dir = ../headers/<vendor>/<version>/linux`, the encoding of the headers, the md5 of
   the two headers it checks, and optionally the library's md5 and full self-reported version.
3. **Generate.**
   ```
   python3 dynload/tools/gen_adapter.py emit-all --config-dir dynload/adapters \
       --out-dir src/dynload/generated --adapter-type-path crate::dynload
   python3 dynload/tools/gen_adapter.py emit-types --config-dir dynload/adapters \
       --out src/dynload/generated/types.rs
   ```
   On a machine that has the library, `gen_adapter.py verify --config <manifest> --lib <library>
   --flow-dir <dir>` compares the library's vtable with the header (no front, nothing started).
   An adapter kept outside rtpx is generated the same way into the caller's own crate (with its
   own `--adapter-type-path`) and passed to `TraderLibrary::open_with`.

The fake vendor library that load tests need is not part of this crate.

## Running the harness

```
cargo test --manifest-path dynload/harness/Cargo.toml -- --test-threads=1
```

Environment: `RTPX_TEST_FLOW_DIR` (a writable directory) and the bundled libraries the start / load tests
open: `RTPX_TEST_BUNDLED_677_SO` (`libs/ctp/linux64/thosttraderapi_se.so`), `RTPX_TEST_ATP_6315_SO`
(`libs/atp/linux64/libthosttraderapi.so`). The start tests use a front on 127.0.0.1 only.

## Platforms

Adapters are generated for x86-64 Linux struct layouts. The callback object (the vendor's `Spi`) is
implemented for `cfg(all(unix, target_arch = "x86_64"))` only; on other Unix targets a library can be
opened and objects created and released, but `TraderHandle::start` returns `LoadError::Unsupported`.
Loading itself (`dlopen`) is implemented on Unix only.
