# saseon-os

The calls [saseon](https://saseon.xiyo.dev) makes to the system that Rust cannot make safe, each with its reason. It is
the one crate of saseon that has `unsafe` code; every other one forbids it.

An app does not depend on this crate.

The optional Windows driver uses the per-user named pipe in `src/driver_pipe.rs`, adapted from
GPUI Kit 1.2.0 under Apache-2.0. The remaining code is licensed under MIT or Apache-2.0, at your option.
