package engine.gfx;

/** Light in an earth-like atmosphere, worked out on the processor: colour of the sun after passing the air and average light from the sky. Matches res/shaders/air.glsl. */
final class Air {
    private static final double RG = 6360, RT = 6460, MIE = 3.996e-3, MIEA = 4.4e-3; private static final double[] RAY = {5.802e-3, 13.558e-3, 33.1e-3}, OZO = {.650e-3, 1.881e-3, .085e-3};
    private static double ray(double h) { return Math.exp(-h / 8); } private static double mie(double h) { return Math.exp(-h / 1.2); } private static double ozo(double h) { return Math.max(0, 1 - Math.abs(h - 25) / 15); }
    /** Share of light that reaches a height (km) from outside the air at the given sine of elevation. */
    static double[] through(double h, double mu, int steps) {
        double r = RG + h, d = r * r * (mu * mu - 1) + RG * RG; if (mu < 0 && d >= 0) return new double[3]; double L = -r * mu + Math.sqrt(Math.max(0, r * r * (mu * mu - 1) + RT * RT)), a = 0, b = 0, c = 0, last = 0;
        for (int i = 0; i < steps; i++) { double q = (i + 1.0) / steps, t1 = L * q * q, t = (last + t1) / 2, dt = t1 - last, y = Math.max(0, Math.sqrt(r * r + t * t + 2 * r * mu * t) - RG); last = t1; a += ray(y) * dt; b += mie(y) * dt; c += ozo(y) * dt; }
        double[] o = new double[3]; for (int k = 0; k < 3; k++) o[k] = Math.exp(-(RAY[k] * a + (MIE + MIEA) * b + OZO[k] * c)); return o;
    }
    /** Light arriving from the whole sky on level ground, divided by pi, for sunlight of strength 1 outside the air. */
    static double[] sky(double sunY) {
        double[] sum = new double[3]; double sx = Math.sqrt(1 - sunY * sunY), wsum = 0; int N = 14;
        for (int j = 0; j < 4; j++) for (int i = 0; i < 6; i++) {
            double y = (j + .5) / 4, s = Math.sqrt(1 - y * y), az = (i + .5) / 6 * Math.PI, x = s * Math.cos(az), z = s * Math.sin(az), mu = x * sx + y * sunY, r = RG + .2, L = -r * y + Math.sqrt(r * r * (y * y - 1) + RT * RT), last = 0; wsum += y;
            double pr = 3 / (16 * Math.PI) * (1 + mu * mu), g = .78, pm = Math.min(6, 3 / (8 * Math.PI) * (1 - g * g) * (1 + mu * mu) / ((2 + g * g) * Math.pow(1 + g * g - 2 * g * mu, 1.5))); double oa = 0, ob = 0, oc = 0;
            for (int k = 0; k < N; k++) { double q = (k + 1.0) / N, t1 = L * q * q, t = (last + t1) / 2, dt = t1 - last; last = t1; double px = x * t, py = r + y * t, pz = z * t, rr = Math.sqrt(px * px + py * py + pz * pz), h = Math.max(0, rr - RG), ms = (px * sx + py * sunY) / rr, a = ray(h), b = mie(h), c = ozo(h); oa += a * dt; ob += b * dt; oc += c * dt; double[] T = through(h, ms, 10); double more = .055 * Math.max(0, Math.min(1, (ms + .12) / .35));
                for (int w = 0; w < 3; w++) sum[w] += y * dt * Math.exp(-(RAY[w] * (oa - a * dt / 2) + (MIE + MIEA) * (ob - b * dt / 2) + OZO[w] * (oc - c * dt / 2))) * ((RAY[w] * a * pr + MIE * b * pm) * T[w] + (RAY[w] * a + MIE * b) * more * (.4 + .6 * T[w])); }
        }
        for (int w = 0; w < 3; w++) sum[w] /= wsum; return sum;
    }
}
