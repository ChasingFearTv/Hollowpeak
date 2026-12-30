package hp;

import java.io.*;
import java.util.Arrays;

/** HPL8 edit payload; one owner, no references escape the request. */
final class EditRequest {
    private static final int RETAIN_WORDS = 8192;
    private final int[][] data = new int[9][];
    private final int[] used = new int[9];
    EditRequest() { Arrays.setAll(data, k -> new int[0]); }

    void read(DataInputStream in, int voxels) throws IOException {
        for (int k = 0; k < 9; k++) {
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
    void releaseLarge() {
        for (int k = 0; k < 9; k++) {
            if (data[k].length > RETAIN_WORDS) data[k] = new int[0];
            used[k] = 0;
        }
    }
}
