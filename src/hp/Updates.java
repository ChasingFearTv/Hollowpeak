package hp;

import engine.core.Json;
import engine.core.Log;
import engine.gfx.Gpu;
import java.io.IOException;
import java.net.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.*;

/** Only published Windows packages are playable updates. Build download links only from validated release names. */
final class Updates {
    private static final String REPO="ChasingFearTv/Hollowpeak";
    private static final String RELEASES="https://github.com/"+REPO+"/releases";
    private static final int MAX_BYTES=2*1024*1024;
    record Package(String tag, String file, String digest, long size) {
        URI page() { return URI.create(RELEASES+"/tag/"+tag); }
        URI download() { return URI.create(RELEASES+"/download/"+tag+"/"+file); }
        boolean automatic() {
            return digest.matches("sha256:[0-9a-f]{64}") && size>0 && size<=(2L<<30);
        }
    }
    record Result(String message, Package update) {}

    static String installed() {
        try {
            return Files.readString(Gpu.res.resolve("version.txt")).strip();
        } catch (IOException e) {
            return System.getProperty("jpackage.app-version","dev");
        }
    }

    // Release tags use vMAJOR.MINOR.PATCH, including builds marked beta on GitHub.
    private static int[] version(String tag) {
        if (!tag.matches("[vV]?[0-9]{1,9}(\\.[0-9]{1,9}){1,2}")) return null;
        String[] parts=tag.replaceFirst("^[vV]","").split("\\.");
        int[] result=new int[3];
        for (int i=0;i<parts.length;i++) result[i]=Integer.parseInt(parts[i]);
        return result;
    }

    static Result parse(String body,String installed) throws IOException {
        if (!(Json.read(body) instanceof List<?> releases)) throw new IOException("Invalid release list");
        Package latest=null;
        int[] best=null;
        boolean unversioned=false;
        for (Object entry:releases) {
            var release=Json.map(entry);
            if (Boolean.TRUE.equals(release.get("draft"))) continue;
            Map<String,Object> windows=null;
            for (Object value:Json.list(release.get("assets"))) {
                var asset=Json.map(value);
                String name=Objects.toString(asset.get("name"),"").toLowerCase(Locale.ROOT);
                if ("uploaded".equals(asset.get("state")) && name.matches("hollowpeak[-_.]windows[a-z0-9._-]*[.]zip")) {
                    windows=asset;
                    break;
                }
            }
            if (windows==null) continue;
            String candidate=Objects.toString(release.get("tag_name"),"");
            int[] number=version(candidate);
            if (number==null) { unversioned=true; continue; }
            if (best==null || Arrays.compare(number,best)>0) {
                best=number;
                latest=new Package(candidate,windows.get("name").toString(),
                    Objects.toString(windows.get("digest"),""),(long)Json.num(windows.get("size"),0));
            }
        }
        int[] local=version(installed);
        if (best!=null && local!=null && Arrays.compare(best,local)>0)
            return new Result("Version "+latest.tag()+" available. Update and restart.",latest);
        if (unversioned || best!=null && local==null)
            return new Result("Unrecognized version. Check GitHub Releases.",null);
        if (best==null) return new Result("No Windows releases published on GitHub yet.",null);
        return new Result("You're up to date.",null);
    }

    static Result check(String installed) {
        try {
            URI api=URI.create("https://api.github.com/repos/"+REPO+"/releases?per_page=30");
            var connection=(HttpURLConnection)api.toURL().openConnection();
            connection.setConnectTimeout(5000);
            connection.setReadTimeout(7000);
            connection.setInstanceFollowRedirects(false);
            connection.setRequestProperty("User-Agent","Hollowpeak-Launcher");
            connection.setRequestProperty("Accept","application/vnd.github+json");
            try {
                int status=connection.getResponseCode();
                if (status==403 || status==429) return new Result("GitHub is busy. Try again later.",null);
                if (status!=200) throw new IOException("GitHub HTTP "+status);
                try (var stream=connection.getInputStream()) {
                    byte[] bytes=stream.readNBytes(MAX_BYTES+1);
                    if (bytes.length>MAX_BYTES) throw new IOException("Release list too large");
                    return parse(new String(bytes,StandardCharsets.UTF_8),installed);
                }
            } finally { connection.disconnect(); }
        } catch (IOException | RuntimeException e) {
            Log.info("Update check unavailable: "+e);
            return new Result("Can't check GitHub right now. You can still play.",null);
        }
    }
}
