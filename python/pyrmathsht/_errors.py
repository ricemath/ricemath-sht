"""Structured input errors shared by the private binding modules."""


class ShtError(ValueError):
    """A rejected input, with the C library's kind, name and reason."""

    def __init__(self, kind: str, name: str, reason: str) -> None:
        self.kind = kind
        self.name = name
        self.reason = reason
        super().__init__(f"{name}: {reason}")


class ShtOverflowError(ShtError, OverflowError):
    """An integer or result cannot fit in the target representation."""
