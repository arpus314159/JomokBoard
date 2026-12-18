package com.android.inputmethod.latin;

public final class RustCore {
    public static final boolean IS_LOADED;

    static {
        boolean loaded = false;
        try {
            System.loadLibrary("rust_core");
            loaded = true;
        } catch (Throwable ignored) {
        }
        IS_LOADED = loaded;
    }

    private RustCore() {}

    public static native int coordBaseIndex(int index);
    public static native int coordXIndex(int index);
    public static native int coordYIndex(int index);
    public static native int coordArrayLen(int arraySize);

    public static int safeCoordBaseIndex(int index) {
        if (!IS_LOADED) {
            return index * 2;
        }
        try {
            return coordBaseIndex(index);
        } catch (Throwable ignored) {
            return index * 2;
        }
    }

    public static int safeCoordXIndex(int index) {
        if (!IS_LOADED) {
            return index * 2;
        }
        try {
            return coordXIndex(index);
        } catch (Throwable ignored) {
            return index * 2;
        }
    }

    public static int safeCoordYIndex(int index) {
        if (!IS_LOADED) {
            return index * 2 + 1;
        }
        try {
            return coordYIndex(index);
        } catch (Throwable ignored) {
            return index * 2 + 1;
        }
    }

    public static int safeCoordArrayLen(int arraySize) {
        if (!IS_LOADED) {
            return arraySize * 2;
        }
        try {
            return coordArrayLen(arraySize);
        } catch (Throwable ignored) {
            return arraySize * 2;
        }
    }
}
