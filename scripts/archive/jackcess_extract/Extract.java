// Extractor B for BD-004 (WK0-01): read every user table of an Access database with Jackcess and stream typed values.
// Run (source-launch mode, JDK 11+): java -cp jackcess-<v>.jar Extract.java <database> [table ...]
// Output, one JSON value per line on stdout (the same protocol as scripts/archive/mdbreader_extract/extract.mjs):
//   {"table": name, "columns": [[name, jackcess type], ...]}, then one JSON array per row,
//   then {"end": name, "rows": n, "declared_rows": table.getRowCount()}
//   {"table": name, "error": message}   when a table cannot be read (it is then unqualified, never guessed)
// Values: null; strings; integers as JSON numbers (Access Byte is unsigned 0-255, so a Java Byte is widened unsigned);
// DOUBLE as Double.toString and FLOAT as Float.toString (both shortest round-trip on JDK 19+); MONEY and NUMERIC as
// BigDecimal.toPlainString; BOOLEAN as true/false; date/time as "uuuu-MM-dd HH:mm:ss.SSS" (Jackcess applies Access's
// day-fraction rules, including dates before 1899-12-30); binary as "hex:" plus lowercase hex; anything else as
// {"other": type, "value": toString}.
import com.healthmarketscience.jackcess.*;
import java.io.*;
import java.math.BigDecimal;
import java.nio.charset.StandardCharsets;
import java.time.LocalDateTime;
import java.time.format.DateTimeFormatter;
import java.util.*;

public class Extract {
    static final DateTimeFormatter DT = DateTimeFormatter.ofPattern("uuuu-MM-dd HH:mm:ss.SSS");

    static void str(StringBuilder sb, String s) {
        sb.append('"');
        for (int i = 0; i < s.length(); i++) {
            char c = s.charAt(i);
            switch (c) {
                case '"': sb.append("\\\""); break;
                case '\\': sb.append("\\\\"); break;
                case '\n': sb.append("\\n"); break;
                case '\r': sb.append("\\r"); break;
                case '\t': sb.append("\\t"); break;
                default:
                    if (c < 0x20) sb.append(String.format("\\u%04x", (int) c)); else sb.append(c);
            }
        }
        sb.append('"');
    }

    static void val(StringBuilder sb, Object v) {
        if (v == null) { sb.append("null"); return; }
        if (v instanceof String) { str(sb, (String) v); return; }
        if (v instanceof Byte) { sb.append(Byte.toUnsignedInt((Byte) v)); return; }
        if (v instanceof Short || v instanceof Integer || v instanceof Long) { sb.append(v); return; }
        if (v instanceof Double) { str(sb, Double.toString((Double) v)); return; }
        if (v instanceof Float) { str(sb, Float.toString((Float) v)); return; }
        if (v instanceof BigDecimal) { str(sb, ((BigDecimal) v).toPlainString()); return; }
        if (v instanceof Boolean) { sb.append(((Boolean) v) ? "true" : "false"); return; }
        if (v instanceof LocalDateTime) { str(sb, ((LocalDateTime) v).format(DT)); return; }
        if (v instanceof byte[]) {
            StringBuilder h = new StringBuilder("hex:");
            for (byte b : (byte[]) v) h.append(String.format("%02x", b));
            str(sb, h.toString());
            return;
        }
        sb.append("{\"other\":");
        str(sb, v.getClass().getSimpleName());
        sb.append(",\"value\":");
        str(sb, v.toString());
        sb.append('}');
    }

    public static void main(String[] args) throws Exception {
        PrintStream out = new PrintStream(new BufferedOutputStream(new FileOutputStream(FileDescriptor.out), 1 << 20),
                                          false, StandardCharsets.UTF_8);
        try (Database db = new DatabaseBuilder().setReadOnly(true).open(new File(args[0]))) {
            db.setDateTimeType(DateTimeType.LOCAL_DATE_TIME);
            List<String> names = new ArrayList<>();
            if (args.length > 1) names.addAll(Arrays.asList(args).subList(1, args.length));
            else names.addAll(new TreeSet<>(db.getTableNames()));
            for (String name : names) {
                StringBuilder sb = new StringBuilder("{\"table\":");
                str(sb, name);
                try {
                    Table t = db.getTable(name);
                    List<? extends Column> cols = t.getColumns();
                    sb.append(",\"columns\":[");
                    for (int i = 0; i < cols.size(); i++) {
                        if (i > 0) sb.append(',');
                        sb.append('[');
                        str(sb, cols.get(i).getName());
                        sb.append(',');
                        str(sb, cols.get(i).getType().toString());
                        sb.append(']');
                    }
                    sb.append("]}");
                    out.println(sb);
                    long n = 0;
                    for (Row r : t) {
                        StringBuilder rs = new StringBuilder("[");
                        for (int i = 0; i < cols.size(); i++) {
                            if (i > 0) rs.append(',');
                            val(rs, r.get(cols.get(i).getName()));
                        }
                        rs.append(']');
                        out.println(rs);
                        n++;
                    }
                    StringBuilder end = new StringBuilder("{\"end\":");
                    str(end, name);
                    end.append(",\"rows\":").append(n).append(",\"declared_rows\":").append(t.getRowCount()).append('}');
                    out.println(end);
                } catch (Exception e) {
                    StringBuilder err = new StringBuilder("{\"table\":");
                    str(err, name);
                    err.append(",\"error\":");
                    str(err, e.getClass().getSimpleName() + ": " + e.getMessage());
                    err.append('}');
                    out.println(err);
                }
            }
        }
        out.flush();
    }
}
