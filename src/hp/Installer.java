package hp;

import engine.core.Log;
import java.io.*;
import java.net.*;
import java.nio.file.*;
import java.security.*;
import java.util.*;
import java.util.function.Consumer;
import java.util.zip.ZipFile;
import javax.swing.JOptionPane;

/** Stage beside the installation, then let an isolated copy swap folders after Windows releases the game. */
final class Installer {
    private static final String EXE="Hollowpeak.exe";
    private static final String VERSION="app/res/version.txt";
    private static final String PREFIX=".hollowpeak-update-";
    private static final Set<String> HOSTS=Set.of("github.com","release-assets.githubusercontent.com","objects.githubusercontent.com");
    private static final long MAX_UNPACKED=12L<<30;

    static Path home() {
        return Path.of(System.getProperty("java.home")).toAbsolutePath().normalize().getParent();
    }

    static boolean packaged(Path root) {
        for (String file:List.of(EXE,"app/Hollowpeak.cfg","app/hollowpeak.jar","runtime/bin/server/jvm.dll",VERSION))
            if (!Files.isRegularFile(root.resolve(file))) return false;
        return true;
    }

    static void start(Updates.Package update,Consumer<String> progress) throws IOException {
        Path root=home();
        if (!packaged(root) || !update.automatic()) throw new IOException("Manual installation required");
        Path work=Files.createTempDirectory(root.getParent(),PREFIX);
        try {
            Path archive=work.resolve("game.zip");
            progress.accept("Downloading "+update.tag()+"…");
            download(update,archive,progress);
            progress.accept("Verifying game files…");
            Path next=unpack(archive,work,update.tag());
            Files.delete(archive);
            if (!packaged(next)) throw new IOException("Missing game files");
            progress.accept("Restarting Hollowpeak…");
            handoff(root,work);
        } catch (IOException | RuntimeException e) {
            cleanup(work);
            throw e;
        }
    }

    private static void download(Updates.Package update,Path archive,Consumer<String> progress) throws IOException {
        URI uri=update.download();
        for (int i=0;i<4;i++) {
            if (!"https".equals(uri.getScheme()) || !HOSTS.contains(uri.getHost()) ||
                    uri.getUserInfo()!=null || (uri.getPort()!=-1 && uri.getPort()!=443))
                throw new IOException("Unexpected release host");
            var conn=(HttpURLConnection)uri.toURL().openConnection();
            conn.setConnectTimeout(8000);
            conn.setReadTimeout(30000);
            conn.setInstanceFollowRedirects(false);
            conn.setRequestProperty("User-Agent","Hollowpeak-Launcher");
            try {
                int status=conn.getResponseCode();
                if (status==302 || status==301 || status==307 || status==308) {
                    uri=uri.resolve(conn.getHeaderField("Location"));
                    continue;
                }
                if (status!=200) throw new IOException("Release download HTTP "+status);
                try (var in=conn.getInputStream()) { receive(in,archive,update,progress); }
                return;
            } finally { conn.disconnect(); }
        }
        throw new IOException("Too many redirects");
    }

    static void receive(InputStream in,Path archive,Updates.Package update,Consumer<String> progress) throws IOException {
        MessageDigest hash;
        try { hash=MessageDigest.getInstance("SHA-256"); }
        catch (NoSuchAlgorithmException e) { throw new IOException(e); }
        try (var out=Files.newOutputStream(archive,StandardOpenOption.CREATE_NEW)) {
            byte[] buf=new byte[131072];
            long total=0, last=-1;
            for (int n;(n=in.read(buf))!=-1;) {
                total+=n;
                if (total>update.size()) throw new IOException("Unexpected download size");
                hash.update(buf,0,n);
                out.write(buf,0,n);
                long percent=total*100/update.size();
                if (percent!=last) progress.accept("Downloading "+update.tag()+"  ·  "+percent+"%");
                last=percent;
            }
            if (total!=update.size() || !update.digest().equals("sha256:"+HexFormat.of().formatHex(hash.digest())))
                throw new IOException("Package verification failed");
        }
    }

    static Path unpack(Path archive,Path work,String tag) throws IOException {
        Path next=Files.createDirectory(work.resolve("Hollowpeak"));
        try (var zip=new ZipFile(archive.toFile())) {
            if (zip.size()>100000) throw new IOException("Too many entries");
            long remaining=MAX_UNPACKED;
            var entries=zip.entries();
            byte[] buf=new byte[131072];
            while (entries.hasMoreElements()) {
                var entry=entries.nextElement();
                String name=entry.getName();
                if (!name.startsWith("Hollowpeak/") || name.contains("\\") || name.contains(":"))
                    throw new IOException("Unexpected installation path");
                for (String part:name.split("/"))
                    if (part.endsWith(".") || part.endsWith(" ")) throw new IOException("Invalid directory name");
                Path path=work.resolve(name).normalize();
                if (!path.startsWith(next)) throw new IOException("Invalid installation path");
                if (entry.isDirectory()) { Files.createDirectories(path); continue; }
                Files.createDirectories(path.getParent());
                try (var in=zip.getInputStream(entry);
                     var out=new BufferedOutputStream(Files.newOutputStream(path,StandardOpenOption.CREATE_NEW))) {
                    for(int n;(n=in.read(buf))!=-1;) {
                        remaining-=n;
                        if (remaining<0) throw new IOException("Package too large");
                        out.write(buf,0,n);
                    }
                }
            }
        }
        if (!Files.readString(next.resolve(VERSION)).strip().equals(tag.replaceFirst("^[vV]","")))
            throw new IOException("Version differs from release tag");
        return next;
    }

    // The copy needs only the old runtime, launcher and Java code. It does not load graphics.
    static void handoff(Path root,Path work) throws IOException {
        Path helper=Files.createDirectory(work.resolve("helper"));
        Files.createDirectory(helper.resolve("app"));
        for (String file:List.of(EXE,"app/Hollowpeak.cfg","app/hollowpeak.jar"))
            Files.copy(root.resolve(file),helper.resolve(file));
        try (var paths=Files.walk(root.resolve("runtime"))) {
            for (Path from:paths.toList()) Files.copy(from,helper.resolve(root.relativize(from)));
        }
        new ProcessBuilder(helper.resolve(EXE).toString(),"--finish-update",
            Long.toString(ProcessHandle.current().pid()),root.getFileName().toString())
            .directory(helper.toFile()).start();
    }

    static void finish(String[] args) {
        try {
            Path helper=home(), work=helper.getParent();
            String name=args[2];
            if (!helper.endsWith("helper") || !work.getFileName().toString().startsWith(PREFIX)
                    || !name.equals(Path.of(name).getFileName().toString()) || name.equals(".") || name.equals(".."))
                throw new IOException("Invalid update location");
            Path target=work.resolveSibling(name);
            Path next=work.resolve("Hollowpeak"), previous=work.resolve("previous");
            if (!packaged(next) || !packaged(target) || Files.isSymbolicLink(target) ||
                    Files.mismatch(target.resolve("app/hollowpeak.jar"),helper.resolve("app/hollowpeak.jar"))!=-1)
                throw new IOException("Installation changed");
            ProcessHandle parent=ProcessHandle.of(Long.parseLong(args[1])).orElse(null);
            if (parent!=null) parent.onExit().get(60,java.util.concurrent.TimeUnit.SECONDS);
            swap(target,next,previous);
        } catch (Exception e) {
            JOptionPane.showMessageDialog(null,"Could not finish the update. Close other copies and try again.\n"
                +e.getMessage(),"Hollowpeak",JOptionPane.ERROR_MESSAGE);
        }
    }

    static void swap(Path target,Path next,Path previous) throws IOException,InterruptedException {
        // The native launcher can outlive its Java child briefly.
        for (int tries=0;;tries++) {
            try { Files.move(target,previous,StandardCopyOption.ATOMIC_MOVE); break; }
            catch (FileSystemException e) { if (tries>=40) throw e; Thread.sleep(250); }
        }
        boolean moved=false;
        try {
            Files.move(next,target,StandardCopyOption.ATOMIC_MOVE);
            moved=true;
            ProcessBuilder launch=new ProcessBuilder(target.resolve(EXE).toString()).directory(target.toFile());
            launch.environment().put("HOLLOWPEAK_PREVIOUS",previous.getParent().getFileName().toString());
            launch.start();
        } catch (IOException e) {
            if (moved) Files.move(target,next,StandardCopyOption.ATOMIC_MOVE);
            Files.move(previous,target,StandardCopyOption.ATOMIC_MOVE);
            throw e;
        }
    }

    /** Called only after the updated game reaches its first frame. Retain any extra files. */
    static void afterRestart() {
        String id=System.getenv("HOLLOWPEAK_PREVIOUS");
        if (id==null || !id.matches("[.]hollowpeak-update-[0-9]+")) return;
        Path root=home(), work=root.resolveSibling(id);
        Thread.ofPlatform().name("release-cleanup").daemon(true).start(()->{
            Path previous=work.resolve("previous"), helper=work.resolve("helper");
            try {
                if (Files.isSymbolicLink(work) || !packaged(previous) ||
                        Files.mismatch(previous.resolve("app/hollowpeak.jar"),helper.resolve("app/hollowpeak.jar"))!=-1)
                    return;
                // Only retire paths supplied by both packages. Never follow links or remove extra files.
                try (var files=Files.walk(previous)) {
                    for (Path old:files.sorted(Comparator.reverseOrder()).toList()) {
                        if (Files.isSymbolicLink(old)) continue;
                        if (Files.isDirectory(old)) {
                            try { Files.delete(old); } catch (DirectoryNotEmptyException keep) { }
                        } else if (Files.isRegularFile(root.resolve(previous.relativize(old)))) deleteGameFile(old);
                    }
                }
                if (!Files.exists(previous)) cleanup(work);
                else Log.info("Additional files preserved in "+previous);
            } catch (IOException e) { Log.info("Previous build remains in "+work); }
        });
    }

    private static void deleteGameFile(Path file) throws IOException {
        // jpackage may mark its Windows launcher read-only.
        if (!Files.isSymbolicLink(file) && file.endsWith(EXE))
            Files.setAttribute(file,"dos:readonly",false);
        Files.deleteIfExists(file);
    }

    private static void cleanup(Path work) {
        if (!work.getFileName().toString().startsWith(PREFIX)) return;
        try (var paths=Files.walk(work)) {
            for (Path p:paths.sorted(Comparator.reverseOrder()).toList()) deleteGameFile(p);
        } catch (IOException e) { Log.info("Update staging files remain at "+work); }
    }
}
