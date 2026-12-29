package hp;

import static hp.Blocks.*;
import engine.gfx.Paint;

/** Warm exposed edges and cool occluded creases, evaluated on the wrapping height field at bake time.
 * Alpha is never written here. Some layers use it for coverage or biome blending instead of height. */
final class Finish {
    private static float clamp(float f, float lo, float hi) { return Math.max(lo, Math.min(hi, f)); }
    private static byte channel(float f) { return (byte)clamp(f + .5f, 0, 255); }

    static void block(int l, byte[] rgba, int n) {
        if (l == X_NONE || l == 58 || l == 59) return;
        boolean cut = Art.holes(l), wood = l >= X_BARK_OAK && l <= X_LOGTOP || l >= X_P_OAK && l <= X_P_CHERRY
                || l == X_CHEST_TOP || l == X_CHEST_SIDE || l == X_DOOR_HI || l == X_DOOR_LO || l == X_SHELF;
        boolean soft = l == X_SNOW || l == X_SAND || l == X_ICE || l == X_MARBLE || l == X_GLASS;
        boolean neutral = l == X_TURF_TOP || l == X_TURF_SIDE || l == X_CRYSTAL || l == X_WOOL ||
                l == X_ROOF || l == X_METAL || l == X_LEAF || l == X_NEEDLE || l == X_TALLGRASS ||
                l == X_FERN || l == X_FROND || l == X_LEAFB || l == X_NEEDLEB;
        float[] h = new float[n*n];
        for (int i=0; i<h.length; i++) {
            int j = 4*i;
            h[i] = cut || l == X_TURF_SIDE ? (rgba[j+1]&255)/255f : (rgba[j+3]&255)/255f;
        }
        float strength = soft ? .42f : cut ? .68f : wood ? .82f : 1;
        for (int y=0; y<n; y++) for (int x=0; x<n; x++) {
            int i=x+y*n, j=i*4;
            if (cut && (rgba[j+3]&255) < 4) continue;
            float relief = curve(h,x,y,n);
            float wash = Paint.fbm2((x+.5f)/n,(y+.5f)/n,wood ? 3 : 7,wood ? 13 : 6,3,l+452);
            float value = strength*(.30f*relief + .18f*wash);
            if (cut && l != X_LEAFB && l != X_NEEDLEB && l != X_BLOSSOMB && l != X_GLASS && l != X_LADDER)
                value += .13f*(.48f-y/(float)n);
            float pigment = neutral ? 0 : strength*(.20f*relief + .14f*wash);
            rgba[j]   = channel((rgba[j]&255)*(1+value+pigment));
            rgba[j+1] = channel((rgba[j+1]&255)*(1+value));
            rgba[j+2] = channel((rgba[j+2]&255)*(1+value-pigment));
        }
    }

    // The two radii pick out both the lips of the cuts and the broader planes between them.
    private static float curve(float[] h, int x, int y, int n) {
        int row = y*n, mask=n-1;
        float sum=0;
        for (int r=3; r<=15; r+=12) {
            sum += h[row+((x-r)&mask)] + h[row+((x+r)&mask)] + h[x+((y-r)&mask)*n] + h[x+((y+r)&mask)*n];
        }
        return clamp(h[row+x] - sum*.125f, -.48f, .40f);
    }

    static void ground(int l, float[] red, float[] green, float[] blue, float[] h, int n) {
        float strength = switch (l) {
            case Grounds.SNOW, Grounds.ICE, Grounds.SAND -> .42f;
            case Grounds.LITTER, Grounds.COINS, Grounds.COMBS, Grounds.GRAVEL -> .55f;
            default -> 1;
        };
        for(int y=0; y<n; y++) for(int x=0; x<n; x++) {
            int i=y*n+x;
            float d=curve(h,x,y,n);
            float tint=Paint.fbm2((x+.5f)/n,(y+.5f)/n,5,5,3,643+l);
            float v=strength*(.39f*d + .13f*tint);
            float p=strength*(.23f*d + .19f*tint);
            red[i] *= 1+v+p;
            green[i] *= 1+v;
            blue[i] *= 1+v-p;
        }
    }
}
