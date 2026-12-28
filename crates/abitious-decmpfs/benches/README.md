# Pressed-data benchmark

From the workspace root run
`cargo bench --locked -p abitious-decmpfs --bench pressed_data`.

The benchmark builds 64 KiB and 2 MiB synthetic symbol tables, encodes them
at zstd level 3 and checks the header and decoded bytes. It warms up once,
then times nine separate calls to the public encoder and decoder. Every
iteration checks the encoded and decoded buffers outside the timers.
No native addon or filesystem compression support is required.

Compare median nanoseconds, sample ranges and section sizes on the same
machine and toolchain. Linux reports peak resident memory for the whole
process when procfs exposes VmHWM. This includes fixtures and both buffers.
