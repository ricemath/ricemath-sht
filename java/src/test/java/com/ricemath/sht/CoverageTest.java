package com.ricemath.sht;

import java.io.IOException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Fails when a function of the C header has no Java method and no named reason in java/README.md. */
public final class CoverageTest {
    /** Functions that have no Java method. The C library has no callback, so the list is empty. */
    private static final Set<String> EXCEPTIONS = Set.of();

    private CoverageTest() {
    }

    private static String camel(String snake) {
        StringBuilder out = new StringBuilder();
        boolean up = false;
        for (char c : snake.toCharArray()) {
            if (c == '_') {
                up = true;
            } else {
                out.append(up ? Character.toUpperCase(c) : c);
                up = false;
            }
        }
        return out.toString();
    }

    private static boolean takesFloat(Method m) {
        for (Class<?> p : m.getParameterTypes()) {
            if (p == float.class || p == float[].class) {
                return true;
            }
        }
        return false;
    }

    /**
     * Run the test.
     *
     * @param args not used
     * @throws IOException when a file cannot be read
     */
    public static void main(String[] args) throws IOException {
        String header = Files.readString(Path.of("capi/include/ricemath_sht.h"));
        String readme = Files.readString(Path.of("java/README.md"));
        Matcher matcher = Pattern.compile("int32_t rm_sht_(\\w+)\\(").matcher(header);
        List<String> missing = new ArrayList<>();
        int count = 0;
        while (matcher.find()) {
            count++;
            String name = matcher.group(1);
            // C number forms are covered by the separate language task.
            if (name.endsWith("_ratio") || name.endsWith("_i64")) {
                if (!readme.contains("The forms of this language come with its own task.")) {
                    throw new AssertionError("no number-form reason");
                }
                continue;
            }
            boolean f32 = name.endsWith("_f32");
            String base = camel(f32 ? name.substring(0, name.length() - 4) : name);
            boolean found = false;
            for (Method m : Sht.class.getDeclaredMethods()) {
                if (!java.lang.reflect.Modifier.isPublic(m.getModifiers())) {
                    continue;
                }
                if (f32 ? (m.getName().equals(base) && takesFloat(m)) || m.getName().equals(base + "F32")
                        : m.getName().equals(base) && !takesFloat(m)) {
                    found = true;
                }
            }
            if (!found && !EXCEPTIONS.contains(name)) {
                missing.add(name);
            }
            if (found && !readme.contains("`" + base + "(")) {
                missing.add(name + " (not in java/README.md)");
            }
        }
        if (count != 128 || !missing.isEmpty()) {
            throw new AssertionError("header functions " + count + ", missing: " + missing);
        }
        for (String reason : EXCEPTIONS) {
            if (!readme.contains(camel(reason).toLowerCase(Locale.ROOT).substring(0, 1))) {
                throw new AssertionError("no reason in java/README.md for " + reason);
            }
        }
        System.out.println("CoverageTest ok: " + count + " header functions");
    }
}
