package hp;

import java.io.*;
import java.nio.file.*;
import java.security.MessageDigest;
import java.util.*;
import java.util.zip.*;

/** Test update integrity and rollback in disposable folders, without contacting GitHub. */
public final class InstallerCheck {
    interface Attempt { void run() throws Exception; }
    static void rejected(Attempt attempt) throws Exception {
        try { attempt.run(); throw new AssertionError("Should have rejected this update"); }
        catch (IOException expected) {}
    }
    static byte[] archive(String file) throws IOException {
        var out=new ByteArrayOutputStream();
        try (var zip=new ZipOutputStream(out)) {
            zip.putNextEntry(new ZipEntry(file));
            zip.write("1.0.2\n".getBytes(java.nio.charset.StandardCharsets.UTF_8));
        }
        return out.toByteArray();
    }

    public static void main(String[] args) throws Exception {
        var work=Files.createTempDirectory("hollowpeak-updater");
        try {
            byte[] bytes=archive("Hollowpeak/app/res/version.txt");
            var sha=HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(bytes));
            var update=new Updates.Package("v1.0.2","Hollowpeak-Windows.zip","sha256:"+sha,bytes.length);
            if (!update.automatic()) throw new AssertionError();
            Path zip=work.resolve("download.zip");
            Installer.receive(new ByteArrayInputStream(bytes),zip,update,s->{});
            Installer.unpack(zip,work,update.tag());
            bytes[10]^=1;
            rejected(()->Installer.receive(new ByteArrayInputStream(bytes),work.resolve("bad.zip"),update,s->{}));
            rejected(()->Installer.unpack(zip,Files.createDirectory(work.resolve("wrong")),"v1.0.3"));
            for (String path:List.of("Hollowpeak/../escaped","Hollowpeak/..\\escaped","Hollowpeak/a:b")) {
                Files.write(zip,archive(path));
                rejected(()->Installer.unpack(zip,Files.createTempDirectory(work,"bad"),update.tag()));
            }
            Path target=Files.createDirectory(work.resolve("Game Folder"));
            Files.writeString(target.resolve("original"),"installed");
            rejected(()->Installer.swap(target,work.resolve("Hollowpeak"),work.resolve("old")));
            if (!Files.readString(target.resolve("original")).equals("installed")) throw new AssertionError();
            System.out.println("Download integrity, version, path and rollback checks passed");
        } finally {
            try (var paths=Files.walk(work)) {
                for (Path p:paths.sorted(Comparator.reverseOrder()).toList()) Files.delete(p);
            }
        }
    }
}
