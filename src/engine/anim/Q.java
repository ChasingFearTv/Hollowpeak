package engine.anim;
/** Quaternion helpers on double[4] {x, y, z, w}. */
public final class Q {
    public static double[] id() { return new double[]{0, 0, 0, 1}; }
    public static double[] mul(double[] a, double[] b) { return new double[]{a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1], a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0], a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3], a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2]}; }
    public static double[] axis(double x, double y, double z, double a) { double s = Math.sin(a / 2), l = Math.sqrt(x * x + y * y + z * z); if (l < 1e-9) return id(); return new double[]{x / l * s, y / l * s, z / l * s, Math.cos(a / 2)}; }
    /** Yaw (y), then pitch (x), then roll (z), in radians. */
    public static double[] euler(double x, double y, double z) { double cx = Math.cos(x / 2), sx = Math.sin(x / 2), cy = Math.cos(y / 2), sy = Math.sin(y / 2), cz = Math.cos(z / 2), sz = Math.sin(z / 2); return new double[]{cy * sx * cz + sy * cx * sz, sy * cx * cz - cy * sx * sz, cy * cx * sz - sy * sx * cz, cy * cx * cz + sy * sx * sz}; }
    public static double[] rot(double[] q, double x, double y, double z) { double tx = 2 * (q[1] * z - q[2] * y), ty = 2 * (q[2] * x - q[0] * z), tz = 2 * (q[0] * y - q[1] * x); return new double[]{x + q[3] * tx + q[1] * tz - q[2] * ty, y + q[3] * ty + q[2] * tx - q[0] * tz, z + q[3] * tz + q[0] * ty - q[1] * tx}; }
    public static double[] inv(double[] q) { return new double[]{-q[0], -q[1], -q[2], q[3]}; }
    public static double[] norm(double[] q) { double l = Math.sqrt(q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]); if (l < 1e-9) return id(); for (int i = 0; i < 4; i++) q[i] /= l; return q; }
    public static double[] lerp(double[] a, double[] b, double t) { double d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3], s = d < 0 ? -1 : 1; double[] r = new double[4]; for (int i = 0; i < 4; i++) r[i] = a[i] + (b[i] * s - a[i]) * t; return norm(r); }
    /** The turn that takes x to n and z as near to u as it can get; n and u need not be of length one. */
    public static double[] frame(double[] n, double[] u) {
        double l = Math.sqrt(n[0] * n[0] + n[1] * n[1] + n[2] * n[2]) + 1e-12, ax = n[0] / l, ay = n[1] / l, az = n[2] / l, k = u[0] * ax + u[1] * ay + u[2] * az, cx = u[0] - k * ax, cy = u[1] - k * ay, cz = u[2] - k * az; l = Math.sqrt(cx * cx + cy * cy + cz * cz) + 1e-12; cx /= l; cy /= l; cz /= l; double bx = cy * az - cz * ay, by = cz * ax - cx * az, bz = cx * ay - cy * ax, t = ax + by + cz;
        if (t > 0) { double s = Math.sqrt(t + 1) * 2; return norm(new double[]{(bz - cy) / s, (cx - az) / s, (ay - bx) / s, s / 4}); } if (ax > by && ax > cz) { double s = Math.sqrt(1 + ax - by - cz) * 2; return norm(new double[]{s / 4, (bx + ay) / s, (cx + az) / s, (bz - cy) / s}); } if (by > cz) { double s = Math.sqrt(1 + by - ax - cz) * 2; return norm(new double[]{(bx + ay) / s, s / 4, (cy + bz) / s, (cx - az) / s}); } double s = Math.sqrt(1 + cz - ax - by) * 2; return norm(new double[]{(cx + az) / s, (cy + bz) / s, s / 4, (ay - bx) / s});
    }
    /** Shortest turn that takes direction a to direction b. */
    public static double[] between(double ax, double ay, double az, double bx, double by, double bz) { double la = Math.sqrt(ax * ax + ay * ay + az * az), lb = Math.sqrt(bx * bx + by * by + bz * bz); if (la < 1e-9 || lb < 1e-9) return id(); ax /= la; ay /= la; az /= la; bx /= lb; by /= lb; bz /= lb; double d = ax * bx + ay * by + az * bz; if (d < -.99999) { double[] p = Math.abs(ax) < .8 ? new double[]{0, az, -ay} : new double[]{-az, 0, ax}; return axis(p[0], p[1], p[2], Math.PI); } return norm(new double[]{ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx, 1 + d}); }
}
