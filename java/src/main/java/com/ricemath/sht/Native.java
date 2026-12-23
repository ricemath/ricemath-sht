package com.ricemath.sht;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/** Calls into the C library. Each call has its own confined arena. */
@SuppressWarnings("restricted")
final class Native {
    private static final String PROPERTY = "ricemath.sht.lib";
    private static final String ENVIRONMENT = "RICEMATH_SHT_LIB";
    private static final Linker LINKER = Linker.nativeLinker();
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static final int DETAIL_SIZE = 4 + 32 + 128;

    private Native() {
    }

    /** A buffer argument: pointer and element count. */
    record Slice(Object array, int width, boolean output) {
    }

    /** Scalars that sit inside the struct in place, such as a complex value. */
    record Val(Object array) {
    }

    /** One struct member with its offset. */
    private record Member(MemoryLayout layout, long offset) {
    }

    static Slice in(Object array, int width) {
        return new Slice(array, width, false);
    }

    static Slice out(Object array, int width) {
        return new Slice(array, width, true);
    }

    static Slice size(long[] array) {
        return new Slice(array, 1, true);
    }

    static Val val(double... values) {
        return new Val(values);
    }

    static Val val(float... values) {
        return new Val(values);
    }

    /** Holder that loads the library once. */
    private static final class Library {
        static final SymbolLookup LOOKUP = load();

        private Library() {
        }
    }

    private static SymbolLookup load() {
        String file = System.mapLibraryName("ricemath_sht_capi");
        String fromProperty = System.getProperty(PROPERTY);
        String fromEnvironment = System.getenv(ENVIRONMENT);
        for (String path : new String[] {fromProperty, fromEnvironment}) {
            if (path != null && !path.isEmpty()) {
                try {
                    return SymbolLookup.libraryLookup(Path.of(path), Arena.global());
                } catch (IllegalArgumentException | UnsupportedOperationException e) {
                    continue;
                }
            }
        }
        String platform = platform(System.getProperty("os.name", ""), System.getProperty("os.arch", ""));
        try (InputStream packed = Native.class.getResourceAsStream("/native/" + platform + "/" + file)) {
            if (packed != null) {
                Path dir = Files.createTempDirectory("ricemath-sht");
                Path target = dir.resolve(file);
                Files.copy(packed, target);
                target.toFile().deleteOnExit();
                dir.toFile().deleteOnExit();
                return SymbolLookup.libraryLookup(target, Arena.global());
            }
        } catch (IOException | IllegalArgumentException e) {
            // Fall through to the system library path.
        }
        try {
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (IllegalArgumentException e) {
            throw missing(platform, file);
        }
    }

    /**
     * Names a platform as the jar folder native/OS-ARCH.
     *
     * @param osName the value of os.name
     * @param arch the value of os.arch
     * @return the platform name, for example linux-x86_64
     */
    static String platform(String osName, String arch) {
        String o = osName.toLowerCase(java.util.Locale.ROOT);
        String os;
        if (o.contains("win")) {
            os = "windows";
        } else if (o.contains("mac") || o.contains("darwin")) {
            os = "macos";
        } else if (o.contains("linux")) {
            os = "linux";
        } else {
            os = o.replaceAll("[^a-z0-9]", "");
        }
        String a = arch.toLowerCase(java.util.Locale.ROOT);
        String cpu;
        if (a.equals("amd64") || a.equals("x86_64")) {
            cpu = "x86_64";
        } else if (a.equals("arm64") || a.equals("aarch64")) {
            cpu = "aarch64";
        } else {
            cpu = a.replaceAll("[^a-z0-9_]", "");
        }
        return os + "-" + cpu;
    }

    /**
     * Builds the error for a platform that the jar does not hold.
     *
     * @param platform the platform name
     * @param file the library file name
     * @return the error
     */
    static UnsatisfiedLinkError missing(String platform, String file) {
        return new UnsatisfiedLinkError("Cannot load the ricemath-sht C library. The jar holds no library for the platform "
            + platform + ". Set the system property " + PROPERTY + " or the environment variable " + ENVIRONMENT
            + " to the file " + file + ", or put " + file + " on the system library path.");
    }

    private static MethodHandle handle(String name, MemoryLayout struct) {
        return HANDLES.computeIfAbsent(name, key -> {
            MemorySegment address = Library.LOOKUP.find("rm_sht_" + key)
                .orElseThrow(() -> new UnsatisfiedLinkError("Missing C function rm_sht_" + key));
            return LINKER.downcallHandle(address,
                FunctionDescriptor.of(ValueLayout.JAVA_INT, struct, ValueLayout.ADDRESS));
        });
    }

    private static void add(List<MemoryLayout> layouts, List<Member> members, long[] offset, MemoryLayout layout) {
        long a = layout.byteAlignment();
        long pad = (a - offset[0] % a) % a;
        if (pad > 0) {
            layouts.add(MemoryLayout.paddingLayout(pad));
            offset[0] += pad;
        }
        layouts.add(layout);
        members.add(new Member(layout, offset[0]));
        offset[0] += layout.byteSize();
    }

    private static ValueLayout element(Object array) {
        if (array instanceof double[]) {
            return ValueLayout.JAVA_DOUBLE;
        }
        if (array instanceof float[]) {
            return ValueLayout.JAVA_FLOAT;
        }
        return ValueLayout.JAVA_LONG;
    }

    private static int length(Object array) {
        return java.lang.reflect.Array.getLength(array);
    }

    /**
     * Call one C function. The fields are the members of the argument struct in order.
     *
     * @param name the C function name without the prefix
     * @param fields the values: Long (size_t), Integer (int32), Double, Float, Grid, Slice or Val
     */
    static void call(String name, Object... fields) {
        List<MemoryLayout> layouts = new ArrayList<>();
        List<Member> members = new ArrayList<>();
        long[] offset = {0};
        for (Object f : fields) {
            switch (f) {
                case Long v -> add(layouts, members, offset, ValueLayout.JAVA_LONG);
                case Integer v -> add(layouts, members, offset, ValueLayout.JAVA_INT);
                case Double v -> add(layouts, members, offset, ValueLayout.JAVA_DOUBLE);
                case Float v -> add(layouts, members, offset, ValueLayout.JAVA_FLOAT);
                case Grid g -> {
                    add(layouts, members, offset, ValueLayout.JAVA_INT);
                    add(layouts, members, offset, ValueLayout.JAVA_LONG);
                    add(layouts, members, offset, ValueLayout.JAVA_LONG);
                }
                case Slice s -> {
                    add(layouts, members, offset, ValueLayout.ADDRESS);
                    add(layouts, members, offset, ValueLayout.JAVA_LONG);
                }
                case Val v -> {
                    for (int i = 0; i < length(v.array()); i++) {
                        add(layouts, members, offset, element(v.array()));
                    }
                }
                default -> throw new IllegalArgumentException("field type");
            }
        }
        long maxAlign = 1;
        for (MemoryLayout l : layouts) {
            maxAlign = Math.max(maxAlign, l.byteAlignment());
        }
        long tail = (maxAlign - offset[0] % maxAlign) % maxAlign;
        if (tail > 0) {
            layouts.add(MemoryLayout.paddingLayout(tail));
        }
        MemoryLayout struct = MemoryLayout.structLayout(layouts.toArray(new MemoryLayout[0]));
        MethodHandle h = handle(name, struct);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment args = arena.allocate(struct);
            MemorySegment detail = arena.allocate(DETAIL_SIZE, 4);
            List<Runnable> after = new ArrayList<>();
            int at = 0;
            for (Object f : fields) {
                switch (f) {
                    case Long v -> args.set(ValueLayout.JAVA_LONG, members.get(at++).offset(), v);
                    case Integer v -> args.set(ValueLayout.JAVA_INT, members.get(at++).offset(), v);
                    case Double v -> args.set(ValueLayout.JAVA_DOUBLE, members.get(at++).offset(), v);
                    case Float v -> args.set(ValueLayout.JAVA_FLOAT, members.get(at++).offset(), v);
                    case Grid g -> {
                        args.set(ValueLayout.JAVA_INT, members.get(at++).offset(), g.family().ordinal());
                        args.set(ValueLayout.JAVA_LONG, members.get(at++).offset(), (long) g.count());
                        args.set(ValueLayout.JAVA_LONG, members.get(at++).offset(), (long) g.longitudes());
                    }
                    case Slice s -> {
                        int n = length(s.array());
                        ValueLayout el = element(s.array());
                        long ptrOffset = members.get(at++).offset();
                        long lenOffset = members.get(at++).offset();
                        MemorySegment data = MemorySegment.NULL;
                        if (n > 0) {
                            data = arena.allocate(el.byteSize() * n, 8);
                            MemorySegment.copy(s.array(), 0, data, el, 0, n);
                            if (s.output()) {
                                MemorySegment copy = data;
                                after.add(() -> MemorySegment.copy(copy, el, 0, s.array(), 0, n));
                            }
                        }
                        args.set(ValueLayout.ADDRESS, ptrOffset, data);
                        args.set(ValueLayout.JAVA_LONG, lenOffset, (long) (n / s.width()));
                    }
                    case Val v -> {
                        for (int i = 0; i < length(v.array()); i++) {
                            long o = members.get(at++).offset();
                            if (v.array() instanceof double[] d) {
                                args.set(ValueLayout.JAVA_DOUBLE, o, d[i]);
                            } else {
                                args.set(ValueLayout.JAVA_FLOAT, o, ((float[]) v.array())[i]);
                            }
                        }
                    }
                    default -> throw new IllegalArgumentException("field type");
                }
            }
            int status;
            try {
                status = (int) h.invoke(args, detail);
            } catch (Error | RuntimeException e) {
                throw e;
            } catch (Throwable e) {
                throw new IllegalStateException(e);
            }
            if (status != 0) {
                String argument = detail.asSlice(4, 32).getString(0);
                String reason = detail.asSlice(36, 128).getString(0);
                throw new ShtException(ErrorKind.fromStatus(status), argument, reason);
            }
            after.forEach(Runnable::run);
        }
    }
}
