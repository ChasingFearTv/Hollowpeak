package hp;

import java.io.DataOutput;
import java.io.IOException;
import java.util.ArrayList;
import java.util.IdentityHashMap;
import java.util.function.IntFunction;

/** One startup export of the original voxel collision geometry, no per-frame Java calls. */
final class CollisionTables {
    private CollisionTables() {}
    static void write(DataOutput out, IntFunction<float[][]> boxes) throws IOException {
        var ids = new IdentityHashMap<float[][], Integer>();
        var groups = new ArrayList<float[][]>();
        int[] lookup = new int[65536];
        for (int v = 0; v < lookup.length; v++) {
            float[][] b = boxes.apply(v);
            if (b == null) throw new IOException("Missing collision shape for voxel " + v);
            Integer id = ids.get(b);
            if (id == null) {
                if (groups.size() >= 4096 || b.length > 256) throw new IOException("Collision table exceeds bounds");
                for (float[] box : b) {
                    if (box.length != 6) throw new IOException("Invalid collision box size");
                    for (int a = 0; a < 3; a++) {
                        if (!Float.isFinite(box[a]) || !Float.isFinite(box[a+3]) || box[a] < -4 || box[a+3] > 5 || box[a] > box[a+3])
                            throw new IOException("Invalid collision bounds for voxel " + v);
                    }
                }
                id = groups.size();
                groups.add(b);
                ids.put(b, id);
            }
            lookup[v] = id;
        }
        out.writeInt(groups.size());
        for (float[][] b : groups) {
            out.writeShort(b.length);
            for (float[] box : b) for (float f : box) out.writeFloat(f);
        }
        for (int id : lookup) out.writeShort(id);
    }
}
