# HTTP types for Makoto

This Kamotsu source package ports the HTTP status and header operations used by a signed Torii reader. It implements the numeric and three-byte status representations, status classes, field-name validation and lowercasing, and byte versus text header values. Each operation reads a bounded range from the caller's buffer. Name validation completes before normalization writes to the destination.

The stock reference is Rust `http` 1.5.0. Compare the reference, interpreter and checked-native results with `python3 conformance/compare.py /path/to/kamotsu`. Run the package checks with `kamotsu test --native`. Request builders, general URI and method types, header maps and HTTP message bodies are outside this port's current scope.
