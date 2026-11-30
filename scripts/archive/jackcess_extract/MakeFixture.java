// Test helper for BD-004: write a small Access 2007 (.accdb) database with Jackcess, shaped like the 2011 Refinery
// ICR Component 1 tables, so the tests drive both real extractors on a real Access file (nothing mocked).
// Run: java -cp jackcess-<v>.jar MakeFixture.java <new .accdb path> [variant]
// The path must not exist (the file is created, never overwritten). Variant "changed" alters one stored value, for the
// replay-changed case. Contents are fixed, so every run writes the same tables and values (Access file bytes may
// still differ between runs; the tests compare extracted CSVs, not .accdb bytes).
import com.healthmarketscience.jackcess.*;
import java.io.File;
import java.math.BigDecimal;
import java.time.LocalDateTime;

public class MakeFixture {
    public static void main(String[] args) throws Exception {
        File f = new File(args[0]);
        if (f.exists()) throw new IllegalStateException(f + " exists; not overwritten");
        boolean changed = args.length > 1 && args[1].equals("changed");
        try (Database db = new DatabaseBuilder(f).setFileFormat(Database.FileFormat.V2007).create()) {
            db.setDateTimeType(DateTimeType.LOCAL_DATE_TIME);
            Table units = new TableBuilder("process_units")
                .addColumn(new ColumnBuilder("facility_id", DataType.TEXT))
                .addColumn(new ColumnBuilder("process_unit_id", DataType.TEXT))
                .addColumn(new ColumnBuilder("throughput_capacity", DataType.DOUBLE))
                .addColumn(new ColumnBuilder("coke_burn", DataType.FLOAT))
                .addColumn(new ColumnBuilder("unit_type_id", DataType.LONG))
                .addColumn(new ColumnBuilder("trains", DataType.BYTE))
                .addColumn(new ColumnBuilder("cost", DataType.MONEY))
                .addColumn(new ColumnBuilder("startup", DataType.SHORT_DATE_TIME))
                .addColumn(new ColumnBuilder("co_boiler", DataType.BOOLEAN))
                .addColumn(new ColumnBuilder("unit_desc", DataType.MEMO))
                .toTable(db);
            units.addRow("01234", "No.7 FCC", 20.770000000000003, 0.1f, 3, (byte) 200, new BigDecimal("1234.5600"),
                         LocalDateTime.of(2010, 11, 5, 11, 0, 0), true, "Fluid \"cat\" cracker, line 1\r\nline 2");
            units.addRow("AK5A0040", "1", -98.0, null, 1, (byte) 0, null, null, false, "");
            units.addRow("AR3D0110", "", changed ? 13.3 : 13.342949863013699, 2.5f, null, null,
                         new BigDecimal("-0.0100"), LocalDateTime.of(1010, 9, 22, 0, 0, 0), null, null);
            units.addRow("TX3B1320", "Résidu – unit 2", 1.0E-7, -0.0f, 2147483647, (byte) 255, new BigDecimal("0"),
                         LocalDateTime.of(2011, 1, 31, 23, 59, 59), true, "comma, \"quote\", tab\there");
            Table contacts = new TableBuilder("cbi_tracking")
                .addColumn(new ColumnBuilder("facility_id", DataType.TEXT))
                .addColumn(new ColumnBuilder("field_name", DataType.TEXT))
                .addColumn(new ColumnBuilder("cbi", DataType.TEXT))
                .toTable(db);
            contacts.addRow("01234", "crude_slate", "[CBI]");
            contacts.addRow("AK5A0040", "alky_feed", null);
            Table early = new TableBuilder("pre_1900_times")
                .addColumn(new ColumnBuilder("facility_id", DataType.TEXT))
                .addColumn(new ColumnBuilder("logged", DataType.SHORT_DATE_TIME))
                .toTable(db);
            // Access stores 1899-12-29 06:00 as -1.25 (negative day, positive time fraction); readers differ here
            early.addRow("01234", LocalDateTime.of(1899, 12, 29, 6, 0, 0));
        }
        System.out.println(f);
    }
}
