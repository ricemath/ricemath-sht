package com.ricemath.sht;

/** Tests the platform names and the error of the loader. */
public final class LoaderTest {
    private LoaderTest() {
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        check("linux-x86_64".equals(Native.platform("Linux", "amd64")), "linux");
        check("macos-aarch64".equals(Native.platform("Mac OS X", "aarch64")), "macos");
        check("windows-x86_64".equals(Native.platform("Windows 11", "amd64")), "windows");
        String message = Native.missing("freebsd-riscv64", "x").getMessage();
        check(message.contains("freebsd-riscv64"), "platform in error");
        check(message.contains("ricemath.sht.lib"), "property in error");
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }
}
