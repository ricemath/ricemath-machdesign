package com.ricemath.machdesign;

/** Given an operating system and architecture name, when the platform is named, then it is one of the jar folders. */
public class LoaderTest {
    static void eq(String want, String got) {
        if (!want.equals(got)) {
            throw new AssertionError("want " + want + ", got " + got);
        }
    }

    public static void main(String[] args) {
        eq("linux-x86_64", Native.platform("Linux", "amd64"));
        eq("linux-aarch64", Native.platform("Linux", "aarch64"));
        eq("macos-aarch64", Native.platform("Mac OS X", "aarch64"));
        eq("macos-x86_64", Native.platform("Mac OS X", "x86_64"));
        eq("windows-x86_64", Native.platform("Windows 11", "amd64"));
        String message = Native.missingPlatform("freebsd-riscv64").getMessage();
        if (!message.contains("freebsd-riscv64") || !message.contains("ricemath.machdesign.library")) {
            throw new AssertionError(message);
        }
        System.out.println("loader: ok");
    }
}
