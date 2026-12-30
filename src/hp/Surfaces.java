package hp;

import static hp.Blocks.*;
import static engine.gfx.Gl.*;
import engine.gfx.Gpu;
import engine.gfx.Pictures;
import java.nio.ByteBuffer;
import java.nio.file.*;
import java.util.*;
import java.util.stream.IntStream;

/** Source textures are shared between block faces and the continuous terrain.
 * The normal block and ground overrides still have final say. */
final class Surfaces {
    static final String[] LAND = {"Turf","Soil","Sand","Snow","Stone","Slate","Red Rock","Clay",
        "Moss","Ice","Skystone","Gravel","Oak Bark",null,"Honeycomb"};
    private static final Map<String,Path> files = Pictures.list("materials");
    static long revision() {
        // A ZIP extraction can change the file times. Hash the sorted asset names and bytes.
        var crc = new java.util.zip.CRC32C();
        byte[] buf = new byte[65536];
        for (var file : files.values()) try (var in = Files.newInputStream(file)) {
            crc.update(file.getFileName().toString().getBytes(java.nio.charset.StandardCharsets.UTF_8));
            crc.update(0);
            for (int n; (n=in.read(buf))>0;) crc.update(buf,0,n);
        } catch (java.io.IOException e) {
            throw new java.io.UncheckedIOException("Cannot read material " + file, e);
        }
        return crc.getValue();
    }

    private static String fixture(int l) {
        return switch(l) {
            case X_LOGTOP -> "Endgrain";
            case X_CACTUS -> "Cactus";
            case X_BARK_PALM -> "Palm";
            case X_CRYSTAL -> "Crystal";
            case X_FURN_FRONT -> "Furnace";
            case X_CHEST_SIDE -> "Chest";
            case X_CHEST_TOP -> "Chest Lid";
            case X_SHELF -> "Bookshelf";
            case X_BENCH_TOP -> "Workbench Top";
            case X_BENCH_SIDE -> "Workbench";
            case X_TIMBER -> "Timber";
            case X_COMB -> "Honeycomb";
            case X_RUNE -> "Runestone";
            case X_LAMP -> "Lamp";
            case X_CAP -> "Cap";
            case X_STEM -> "Stem";
            default -> null;
        };
    }
    private static String sample(int l) {
        return switch (l) {
            case X_BARK_OAK -> "Oak Bark";
            case X_BARK_BIRCH -> "Birch Bark";
            case X_BARK_PINE, X_BARK_CHERRY -> "Pine Bark";
            case X_BARK_ANCIENT -> "Heartwood";
            case X_P_OAK, X_BENCH_TOP, X_BENCH_SIDE, X_CHEST_TOP, X_CHEST_SIDE,
                 X_DOOR_LO, X_DOOR_HI, X_BED_SIDE -> "Oak";
            case X_P_BIRCH -> "Birch";
            case X_P_PINE, X_P_PALM -> "Pine";
            case X_P_CHERRY -> "Cherry";
            case X_BR_STONE, X_FURN_SIDE -> "Stone Bricks";
            case X_BR_CLAY -> "Clay Bricks";
            case X_BR_SAND -> "Sandstone Bricks";
            case X_BR_MOSSY -> "Mossy Bricks";
            case X_BR_SLATE -> "Slate Bricks";
            case X_COBBLE -> "Cobblestone";
            case X_THATCH -> "Thatch";
            case X_PLASTER, X_TIMBER -> "Plaster";
            case X_MARBLE -> "Marble";
            case X_METAL -> "Iron";
            case X_ROOF -> "Shingles";
            case X_WOOL, X_BED_TOP -> "Wool";
            case X_STONE, X_ORE, X_DEEPORE, X_BEDROCK, X_RUNE -> "Stone";
            case X_DIRT, X_TILTH -> "Soil";
            case X_REDROCK -> "Red Rock";
            case X_SAND -> "Sand";
            case X_SNOW -> "Snow";
            case X_SLATE -> "Slate";
            case X_CLAY -> "Clay";
            case X_ICE -> "Ice";
            case X_MOSS -> "Moss";
            case X_SKYSTONE -> "Skystone";
            case X_TURF_TOP -> "Turf";
            case X_PATH -> "Gravel";
            default -> null;
        };
    }

    private record Tile(int[] color, byte[] height, double[] mean) {}
    private static Tile read(String name, boolean repeat) {
        if (name == null) return null;
        Path f = files.get(Pictures.key(name));
        if (f == null) return null;
        var src = Pictures.load(f);
        if (src == null) return null;
        var square=Pictures.square(src);
        var im = Pictures.scale(repeat ? Pictures.even(Pictures.seamless(square),.58) : square,512,512);
        return new Tile(im.p, Pictures.height(im), Pictures.mean(im));
    }

    private static float mix(float a,float b,float t) { return a + (b-a)*t; }
    private static float sat(float x) { return Math.min(1,Math.max(0,x)); }
    private static byte pack(float f) { return (byte)Math.round(255*sat(f)); }
    private static float value(int pixel,int k) { return (pixel >> (16-8*k) & 255)/255f; }
    private static float relative(Tile tile,int i,int k) {
        return (float)(value(tile.color[i],k)*255/Math.max(tile.mean[k],15));
    }

    static void terrain(int l,float[] r,float[] g,float[] b,float[] h) {
        Tile tile = l < LAND.length ? read(LAND[l],true) : null;
        if (tile == null) return;
        float strength = switch (l) {
            case Grounds.SNOW, Grounds.ICE, Grounds.SAND -> .38f;
            case Grounds.TURF, Grounds.MOSS -> .54f;
            default -> .82f;
        };
        float[][] channels = {r,g,b};
        for(int i=0;i<h.length;i++) {
            for (int k=0;k<3;k++) channels[k][i]=mix(channels[k][i],relative(tile,i,k),strength);
            h[i]=mix(h[i],(tile.height[i]&255)/255f,strength*.84f);
        }
    }

    private static float brightness(byte[] d) {
        double s=0,n=0;
        for(int i=0;i<d.length;i+=4) { int a=d[i+3]&255; if(a<128) continue; s+=(d[i]&255)*.28+(d[i+1]&255)*.59+(d[i+2]&255)*.13; n+=255; }
        return n==0 ? .6f : (float)(s/n);
    }
    private static float brightness(Pictures.Img m) {
        double s=0,n=0;
        for(int c : m.p) { if((c>>>24)<128) continue; s+=.14+.98*(value(c,0)*.28+value(c,1)*.59+value(c,2)*.13); n++; }
        return n==0 ? .6f : (float)(s/n);
    }
    /** One picture of a plant becomes a low bunch of small ones: a single flower as large as a block looks wrong. */
    private static Pictures.Img bunch(Pictures.Img a) {
        a=Pictures.trim(a);
        var o=new Pictures.Img(512,512);
        for(double[] q : new double[][]{{.27,.50},{.73,.46},{.50,.56},{.17,.36},{.84,.35},{.52,.40}}) {
            double s=Math.min(512*q[1]/a.h,512*.40/a.w);
            var b=Pictures.scale(a,Math.max(1,(int)(a.w*s)),Math.max(1,(int)(a.h*s)));
            Pictures.put(o,b,Math.max(0,Math.min(512-b.w,(int)(512*q[0])-b.w/2)),512-b.h);
        }
        return o;
    }

    private static boolean foliage(int l,byte[] d) {
        String name=switch(l) {
            case X_FL_RED -> "Poppy";
            case X_FL_YELLOW -> "Sunbloom";
            case X_FL_BLUE -> "Skybell";
            case X_FL_WHITE -> "Daisy";
            case X_REED -> "Reeds";
            case X_FERN -> "Fern";
            case X_DEADBUSH -> "Dry grass";
            case X_TALLGRASS -> "Tall grass";
            case X_SAPLING -> "Sapling";
            case X_LILY -> "Lily";
            case X_MOONBLOOM -> "Moonbloom";
            case X_HEATHER -> "Heather";
            case X_LEAF,X_LEAFB,X_LEAFCUBE -> "Oak leaves";
            case X_NEEDLE,X_NEEDLEB -> "Pine needles";
            case X_BLOSSOM,X_BLOSSOMB -> "Blossoms";
            case X_FROND -> "Frond";
            default -> null;
        };
        if(name==null)return false;
        Path path=files.get(Pictures.key(name));
        if(path==null)return false;
        var source=Pictures.load(path);
        if(source==null)return false;
        boolean cluster=l==X_LEAFB || l==X_NEEDLEB || l==X_BLOSSOMB || l==X_LEAFCUBE;
        boolean tinted=cluster || l==X_LEAF || l==X_NEEDLE || l==X_BLOSSOM || l==X_FROND || l==X_FERN || l==X_TALLGRASS;
        var im=l>=X_FL_RED && l<=X_FL_WHITE || l==X_MOONBLOOM ? bunch(source) : Pictures.scale(source,512,512);
        // Leaves take their colour from the tree and the land, so they have to be as bright as the painted ones were.
        float even=tinted && l!=X_LEAFCUBE ? brightness(d)/Math.max(.05f,brightness(im)) : 1;
        for(int y=0;y<512;y++) for(int x=0;x<512;x++) {
            int i=x+y*512;
            int c=im.p[i];
            if(cluster) {
                // Rotate and interleave the branches to keep the voxel canopy dense.
                for(int k=1;k<=4;k++){
                    int a=(x*2+k*207)&511,b=(y*2+k*91)&511;
                    int q=im.p[switch(k){case 1->a+512*b;case 2->b+512*(511-a);case 3->511-a+512*(511-b);default->511-b+512*a;}];
                    if((q>>>24)>(c>>>24)) c=q;
                }
            }
            float grey=.14f+.98f*(value(c,0)*.28f+value(c,1)*.59f+value(c,2)*.13f);
            if(l==X_LEAFCUBE) {
                for(int ch=0;ch<3;ch++)d[i*4+ch]=pack((d[i*4+ch]&255)/255f*(.68f+.65f*grey));
                continue;
            }
            for(int ch=0;ch<3;ch++)d[i*4+ch]=pack(tinted ? grey*even : value(c,ch));
            d[i*4+3]=(byte)(c>>>24);
        }
        return true;
    }

    private static void edge(int l,byte[] d) {
        var sub=read(l==X_MOSS_SIDE?"Stone":"Soil",true);
        var top=read(l==X_MOSS_SIDE?"Moss":l==X_SNOW_SIDE?"Snow":"Turf",true);
        if(sub==null||top==null)return;
        for(int i=0;i<512*512;i++) {
            int j=i*4;
            float cover=(d[j+3]&255)/255f;
            float t=l==X_TURF_SIDE?cover:sat((cover-.22f)*2);
            for(int k=0;k<3;k++) {
                float tex=mix(relative(sub,i,k),relative(top,i,l==X_TURF_SIDE?1:k),t);
                d[j+k]=pack((d[j+k]&255)/255f*(.28f+.72f*tex));
            }
            if (l!=X_TURF_SIDE) d[j+3]=pack(.62f*cover+.38f*mix((sub.height[i]&255)/255f,(top.height[i]&255)/255f,t));
        }
    }

    static void face(int l,byte[] d) {
        if(foliage(l,d))return;
        if(l==X_TURF_SIDE||l==X_SNOW_SIDE||l==X_MOSS_SIDE){edge(l,d);return;}
        if(l==X_GLASS || l==X_LADDER) {
            Tile oak=read("Oak",true);
            if(oak!=null)for(int i=0;i<512*512;i++){
                int p=i*4;
                if(d[p+3]==0)continue;
                boolean post=l==X_LADDER? Math.abs(i%512-256)>126 : Math.abs(i%512-256)>227;
                int uv=post?(i>>9)+512*(511-(i&511)):i;
                for(int k=0;k<3;k++)d[p+k]=pack((d[p+k]&255)/255f*(.19f+.81f*relative(oak,uv,k)));
            }
            return;
        }
        Tile detail = read(fixture(l),l==X_CACTUS || l==X_BARK_PALM || l==X_CRYSTAL || l==X_CAP || l==X_STEM);
        if (detail!=null) {
            for(int i=0;i<detail.color.length;i++) {
                int p=i*4, c=detail.color[i];
                float r=value(c,0), g=value(c,1), b=value(c,2);
                float h=(detail.height[i]&255)/255f;
                if (l==X_BENCH_TOP) h=.49f+.02f*h;
                if (l==X_RUNE) h=mix(h,.17f,sat((b-r-.08f)*4));
                if (l==X_LAMP) h=mix(.62f+.22f*h,.35f,sat((g-r)*3));
                if (l==X_FURN_FRONT && r-b>.25f) h*=.34f;
                if (l==X_TIMBER) h=mix(.43f+.15f*h,.78f,sat((.57f-g)*4));
                d[p]=pack(r); d[p+1]=pack(g); d[p+2]=pack(b); d[p+3]=pack(h);
            }
            return;
        }
        Tile tile = read(sample(l),true);
        if (tile == null) return;
        boolean neutral = l==X_ROOF || l==X_METAL || l==X_WOOL || l==X_TURF_TOP;
        boolean pattern = l>=X_BR_STONE && l<=X_BR_SLATE || l==X_COBBLE || l==X_FURN_SIDE ||
            l==X_ROOF || l==X_WOOL || l==X_THATCH || l>=X_BARK_OAK && l<=X_BARK_ANCIENT;
        boolean timber = l>=X_P_OAK && l<=X_P_CHERRY;
        boolean fixture = l==X_TIMBER || l==X_TILTH || l==X_METAL || l==X_RUNE || l==X_BED_TOP ||
            l==X_BED_SIDE || l==X_BENCH_TOP || l==X_BENCH_SIDE || l==X_CHEST_TOP || l==X_CHEST_SIDE ||
            l==X_DOOR_LO || l==X_DOOR_HI;
        for (int i=0;i<tile.color.length;i++) {
            int p=i*4;
            float z=(d[p+3]&255)/255f;
            float v=(tile.height[i]&255)/255f;
            if (l==X_BR_CLAY) {
                // Pale mortar is brighter than the red clay, but sits behind its face.
                float red = value(tile.color[i],0)-value(tile.color[i],1);
                v=mix(.20f,v,sat((red-.04f)*7));
            }
            float amount=pattern ? .94f : fixture ? .37f : timber ? .78f*sat(2*z) : .68f;
            if (l==X_RUNE && (d[p+1]&255)>194) continue;
            for(int k=0;k<3;k++) {
                float a=(d[p+k]&255)/255f, rel=relative(tile,i,neutral ? 1 : k);
                float scan=neutral ? rel*(l==X_ROOF ? .62f : .74f) : value(tile.color[i],k);
                if(l==X_DEEPORE || l==X_BEDROCK || l==X_BARK_CHERRY || l==X_P_PALM) scan=a*rel;
                if(fixture) scan=a*rel;
                d[p+k]=pack(mix(a,scan,amount));
            }
            if (l>=X_BR_STONE && l<=X_BR_SLATE) {
                int row=i/512;
                float edge=sat((4-Math.min(row,511-row))*.26f);
                v=mix(v,.14f,edge);
                for (int k=0;k<3;k++) d[p+k]=pack((d[p+k]&255)/255f*(1-.39f*edge));
            }
            d[p+3]=pack(fixture || timber ? z+(v-.55f)*amount*.65f : mix(z,v,amount));
        }
    }

    // RG = signed tangent normal XY, B = perceptual roughness, A = emission mask.
    // Keep this array at 256 even with 1K overrides. The height channel stays at full resolution.
    static final int RES=256;
    /** near: size of the array, RES or twice as much; more: how many materials of the library follow, with maps of their own. */
    static int upload(byte[][] baked,byte[][][] overrides,int levels,int[] looks,int near,int more) {
        int layers=overrides.length;
        int id=Gpu.tex3(GL_TEXTURE_2D_ARRAY,GL_RGBA8,near,near,layers+more,1+Integer.numberOfTrailingZeros(near),GL_LINEAR,GL_REPEAT);
        byte[][] maps=new byte[layers][];
        IntStream.range(0,layers).parallel().forEach(l -> {
            byte[] rgba=overrides[l]!=null ? overrides[l][Integer.numberOfTrailingZeros(Art.N/RES)] : baked[l*levels+1];
            maps[l]=map(l,rgba,looks[l]);
            for(int s=RES;s<near;s*=2) maps[l]=Textures.twice(maps[l]);
        });
        ByteBuffer b=ByteBuffer.allocateDirect(near*near*4);
        for(int l=0;l<layers;l++) {
            b.clear(); b.put(maps[l]).flip();
            glTextureSubImage3D(id,0,0,0,l,near,near,1,GL_RGBA,GL_UNSIGNED_BYTE,b);
        }
        for(int from=0;from<more;from+=16) {
            int o=from;
            byte[][] some=new byte[Math.min(16,more-o)][];
            IntStream.range(0,some.length).parallel().forEach(k -> some[k]=Library.surface(o+k,near));
            for(int k=0;k<some.length;k++) {
                b.clear(); b.put(some[k]).flip();
                glTextureSubImage3D(id,0,0,0,layers+o+k,near,near,1,GL_RGBA,GL_UNSIGNED_BYTE,b);
            }
        }
        glGenerateTextureMipmap(id);
        glTextureParameterf(id,GL_TEXTURE_MAX_ANISOTROPY,4);
        return id;
    }

    private static float height(byte[] d,int x,int y) {
        return (d[4*((x&255)+(y&255)*RES)+3]&255)/255f;
    }

    static byte[] map(int l,byte[] d,int look) {
        byte[] out=new byte[d.length];
        float shine=(look&255)/255f;
        float slope=switch(l) {
            case X_METAL,X_MARBLE,X_BED_TOP,X_WOOL,X_LAMP -> .65f;
            case X_BR_STONE,X_BR_CLAY,X_BR_MOSSY,X_BR_SAND,X_BR_SLATE,X_COBBLE,X_FURN_SIDE -> 2.7f;
            default -> 2.3f;
        };
        if(Art.holes(l) || l==X_TURF_SIDE) slope=0;
        for(int y=0;y<RES;y++) for(int x=0;x<RES;x++) {
            int i=4*(x+RES*y);
            float r=(d[i]&255)/255f,g=(d[i+1]&255)/255f,b=(d[i+2]&255)/255f,z=height(d,x,y);
            float dx=slope*(height(d,x-1,y)-height(d,x+1,y));
            float dy=slope*(height(d,x,y-1)-height(d,x,y+1));
            float nz=(float)(1/Math.sqrt(1+dx*dx+dy*dy));
            float burnish=sat(.45f+z*.64f+(r+g+b-1.5f)*.16f-(1-nz)*.5f);
            float emission=0;
            if ((look&engine.gfx.Renderer.GLOW_RUNE)!=0) emission=sat((b-r-.10f)*4.5f)*sat((b-.38f)*3.2f);
            else if ((look&engine.gfx.Renderer.GLOW_FIRE)!=0) emission=sat((r-b-.24f)*3.5f)*sat((r-.49f)*3);
            else if (l==X_LAMP) emission=sat((g-r-.04f)*3.1f)*sat((b-.29f)*2.5f);
            else if ((look&engine.gfx.Renderer.CRYSTAL)!=0) emission=sat((r-.38f)*1.7f);
            else if (l==X_CAP) emission=sat((g-.30f)*2);
            out[i]=pack(.5f+.5f*dx*nz);
            out[i+1]=pack(.5f+.5f*dy*nz);
            out[i+2]=pack(1-shine*(.36f+.73f*burnish));
            out[i+3]=pack(emission);
        }
        return out;
    }
}
