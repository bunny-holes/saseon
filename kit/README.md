# saseon-kit

Code [saseon](https://saseon.xiyo.dev) takes from [GPUI Kit](https://github.com/longbridge/gpui-kit), under GPUI Kit's
own licence: the size trait its parts share, the bookkeeping of a message list and of a window's dialogs and
notifications, where a window that draws its frame is resized from, its live region, its scroll area, the row positions
of a list, the chart and diff controls, the optional desktop driver and the UI test helpers.

Every file says in its header the Kit version, commit and path it came from and what saseon changed. An app does not
depend on this crate: saseon re-exports what an app needs.

Licensed under Apache-2.0, as GPUI Kit is.
