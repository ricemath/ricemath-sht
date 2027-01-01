/* Check of docs/excel-xll.md against the XLL.
 * This file is part of the harness: harness.c includes it after the registration data.
 * Rule 1: the example lines, made by the exported UDFs, equal the text block after the marker.
 * Rule 2: the document names every registered Excel id as `SHT.<ID>`. */

#define DOC_PATH "docs/excel-xll.md"
#define DOC_MARKER "<!-- expected output of the XLL harness example -->"
#define DOC_LINES 8U
#define DOC_LINE_CAP 160U
#define DOC_CAP 262144U

static char g_doc[DOC_CAP];

/* Reads the whole document. Returns 0 when the file is missing or too long. */
static int doc_read(void)
{
    size_t length = 0U;
    FILE *file = fopen(DOC_PATH, "rb");
    if (file == NULL) {
        return 0;
    }
    length = fread(g_doc, 1U, DOC_CAP - 1U, file);
    (void)fclose(file);
    g_doc[length] = '\0';
    return length > 0U && length < DOC_CAP - 1U;
}

/* Text of one number or error result, 12 significant digits. */
static void doc_text(char *dest, size_t cap, const XLOPER12 *r)
{
    if (r != NULL && r->xltype == xltypeNum) {
        (void)snprintf(dest, cap, "%.12g", r->val.num);
    } else if (is_error(r, xlerrNum)) {
        (void)snprintf(dest, cap, "#NUM!");
    } else if (is_error(r, xlerrValue)) {
        (void)snprintf(dest, cap, "#VALUE!");
    } else {
        (void)snprintf(dest, cap, "unexpected result");
    }
}

/* The example: three UDFs of different modules and one #NUM! case. */
static size_t doc_example(HMODULE xll, char lines[][DOC_LINE_CAP])
{
    char text[64];
    fn_d3 value = (fn_d3)find(xll, "xll_legendre_value");
    fn_d4 spin = (fn_d4)find(xll, "xll_spin_value");
    fn_d1 pixels = (fn_d1)find(xll, "xll_equal_area_pixels");
    if (value == NULL || spin == NULL || pixels == NULL) {
        return 0U;
    }
    doc_text(text, sizeof text, value(2.0, 4.0, 0.5));
    (void)snprintf(lines[0], DOC_LINE_CAP, "SHT.LEGENDRE_VALUE(2, 4, 0.5) = %s", text);
    doc_text(text, sizeof text, spin(2.0, 1.0, 3.0, 0.8));
    (void)snprintf(lines[1], DOC_LINE_CAP, "SHT.SPIN_VALUE(2, 1, 3, 0.8) = %s", text);
    doc_text(text, sizeof text, pixels(2.0));
    (void)snprintf(lines[2], DOC_LINE_CAP, "SHT.EQUAL_AREA_PIXELS(2) = %s", text);
    doc_text(text, sizeof text, value(5.0, 2.0, 0.5));
    (void)snprintf(lines[3], DOC_LINE_CAP, "SHT.LEGENDRE_VALUE(5, 2, 0.5) = %s", text);
    return 4U;
}

/* Compares the example with the block after the marker; prints the first differing line. */
static void doc_compare(size_t count, const char *lines)
{
    const char *cursor = strstr(g_doc, DOC_MARKER);
    char message[TEXT_CAP];
    check(cursor != NULL, "document has the example marker");
    if (cursor == NULL) {
        return;
    }
    cursor = strstr(cursor, "```text\n");
    check(cursor != NULL, "document has a text block after the marker");
    if (cursor == NULL) {
        return;
    }
    cursor += strlen("```text\n");
    for (size_t i = 0U; i < count; i++) {
        const char *end = strchr(cursor, '\n');
        size_t length = end == NULL ? strlen(cursor) : (size_t)(end - cursor);
        int same = strlen(&lines[i * DOC_LINE_CAP]) == length && strncmp(cursor, &lines[i * DOC_LINE_CAP], length) == 0;
        if (!same) {
            (void)snprintf(message, sizeof message, "document example line %lu differs", (unsigned long)(i + 1U));
            check(0, message);
            (void)printf("  expected: %s\n  document: %.*s\n", &lines[i * DOC_LINE_CAP], (int)length, cursor);
            return;
        }
        cursor = end == NULL ? cursor + length : end + 1;
    }
    check(strncmp(cursor, "```", 3U) == 0, "document example has no extra line");
}

static void test_docs(HMODULE xll)
{
    char lines[DOC_LINES][DOC_LINE_CAP];
    size_t count = 0U;
    char needle[TEXT_CAP];
    char message[TEXT_CAP];
    if (!doc_read()) {
        check(0, "docs/excel-xll.md is missing or empty");
        return;
    }
    count = doc_example(xll, lines);
    check(count > 0U, "example lines are made");
    doc_compare(count, &lines[0][0]);
#define DOC_ID(name_, id_, shape_, types_, argnames_, help_)            \
    (void)snprintf(needle, sizeof needle, "`SHT." id_ "`");             \
    (void)snprintf(message, sizeof message, "document names SHT." id_); \
    check(strstr(g_doc, needle) != NULL, message);
    XLL_UDF_LIST(DOC_ID)
#undef DOC_ID
    check(strstr(g_doc, "TODO") == NULL, "document has no TODO");
}
