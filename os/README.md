# saseon-os

The calls [saseon](https://saseon.xiyo.dev) makes to the system that Rust cannot make safe, each with its reason. It is
the one crate of saseon that has `unsafe` code; every other one forbids it.

An app does not depend on this crate.

Licensed under MIT or Apache-2.0, at your option.
