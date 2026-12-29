package engine.core;
/** Column-major 4x4 matrices in float[16]. */
public final class M4 {
    public static float[] id() { float[] m = new float[16]; m[0] = m[5] = m[10] = m[15] = 1; return m; }
    public static float[] mul(float[] a, float[] b) { float[] r = new float[16]; for (int c = 0; c < 4; c++) for (int i = 0; i < 4; i++) { float s = 0; for (int k = 0; k < 4; k++) s += a[i + k * 4] * b[k + c * 4]; r[i + c * 4] = s; } return r; }
    public static float[] translate(double x, double y, double z) { float[] m = id(); m[12] = (float) x; m[13] = (float) y; m[14] = (float) z; return m; }
    /** Reversed, infinite depth: 1 at the near plane, 0 at the horizon. */
    public static float[] persp(double fovY, double aspect, double near) { double f = 1 / Math.tan(fovY / 2); float[] m = new float[16]; m[0] = (float) (f / aspect); m[5] = (float) f; m[11] = -1; m[14] = (float) near; return m; }
    /** View rotation for yaw (0 looks towards -z, turning right is positive) and pitch (up is positive). */
    public static float[] view(double yaw, double pitch, double roll) {
        double cy = Math.cos(yaw), sy = Math.sin(yaw), cp = Math.cos(pitch), sp = Math.sin(pitch); double[] f = {sy * cp, sp, -cy * cp}, r = {cy, 0, sy}, u = {-sy * sp, cp, cy * sp}; double c = Math.cos(roll), s = Math.sin(roll); float[] m = id();
        for (int i = 0; i < 3; i++) { double rr = r[i] * c + u[i] * s, uu = u[i] * c - r[i] * s; m[i * 4] = (float) rr; m[i * 4 + 1] = (float) uu; m[i * 4 + 2] = (float) -f[i]; } return m;
    }
    public static float[] inv(float[] m) {
        double[] a = new double[32]; for (int r = 0; r < 4; r++) { for (int c = 0; c < 4; c++) a[r * 8 + c] = m[r + c * 4]; a[r * 8 + 4 + r] = 1; }
        for (int i = 0; i < 4; i++) { int p = i; for (int r = i + 1; r < 4; r++) if (Math.abs(a[r * 8 + i]) > Math.abs(a[p * 8 + i])) p = r; if (p != i) for (int c = 0; c < 8; c++) { double t = a[i * 8 + c]; a[i * 8 + c] = a[p * 8 + c]; a[p * 8 + c] = t; } double d = a[i * 8 + i]; for (int c = 0; c < 8; c++) a[i * 8 + c] /= d; for (int r = 0; r < 4; r++) if (r != i) { double f = a[r * 8 + i]; for (int c = 0; c < 8; c++) a[r * 8 + c] -= f * a[i * 8 + c]; } }
        float[] o = new float[16]; for (int r = 0; r < 4; r++) for (int c = 0; c < 4; c++) o[r + c * 4] = (float) a[r * 8 + 4 + c]; return o;
    }
}
