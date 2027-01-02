package hp;

import java.io.*;
import java.util.Arrays;

/** HPL9 edit payload; one owner, no references escape the request. */
final class EditRequest {
    private static final int RETAIN_WORDS = 8192;
    private final int[][] data = new int[9][];
    private final int[] used = new int[9];
    // Cache entries remain pristine. Undo words are owned by the request,
    // not the cache; one packed original cell + density per edited index.
    private final int[][] undo = new int[9][];
    private final int[] applied = new int[9];
    EditRequest() { Arrays.setAll(data, k -> new int[0]); Arrays.setAll(undo, k -> new int[0]); }

    void read(DataInputStream in, int voxels) throws IOException {
        for (int k = 0; k < 9; k++) {
            if (applied[k] != 0) throw new IllegalStateException("Unrestored edit overlay");
            int count = in.readInt();
            if (count < 0 || count > voxels) throw new IOException("Invalid edit count: " + count);
            int words = Math.multiplyExact(count, 2);
            if (data[k].length < words) {
                int capacity = words <= RETAIN_WORDS ? Math.min(RETAIN_WORDS, Math.max(words, data[k].length * 2)) : words;
                data[k] = new int[capacity];
            }
            used[k] = words;
            for (int j = 0; j < words; j += 2) {
                int index = in.readInt();
                if (index < 0 || index >= voxels) throw new IOException("Invalid edit index: " + index);
                data[k][j] = index;
                data[k][j + 1] = in.readShort();
            }
        }
    }
    int length(int k) { return used[k]; }
    int word(int k, int j) { return data[k][j]; }
    /** Apply the complete snapshot temporarily, including duplicate writes in wire order. */
    void apply(int k, short[] cells, byte[] density) {
        if (applied[k] != 0 || cells.length != density.length) throw new IllegalStateException("Invalid edit overlay");
        int count = used[k] / 2;
        if (undo[k].length < count) undo[k] = new int[count];
        for (int j = 0; j < used[k]; j += 2) {
            int i = data[k][j];
            short word = (short)data[k][j+1];
            undo[k][j/2] = (cells[i] & 65535) | ((density[i] & 255) << 16);
            cells[i] = word;
            density[i] = (byte)(word > 0 && word < 30 ? 70 : word == 30 ? 0 : -128);
            applied[k]++;
        }
    }
    /** Reverse order is essential when a request contains duplicate indices. */
    void restore(int k, short[] cells, byte[] density) {
        while (applied[k] != 0) {
            int j = --applied[k];
            int i = data[k][j*2], old = undo[k][j];
            cells[i] = (short)old;
            density[i] = (byte)(old >>> 16);
        }
    }
    void releaseLarge() {
        for (int k = 0; k < 9; k++) {
            if (applied[k] != 0) throw new IllegalStateException("Unrestored edit overlay");
            if (undo[k].length > RETAIN_WORDS / 2) undo[k] = new int[0];
            if (data[k].length > RETAIN_WORDS) data[k] = new int[0];
            used[k] = 0;
        }
    }
}
