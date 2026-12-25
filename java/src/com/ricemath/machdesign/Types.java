package com.ricemath.machdesign;

import java.util.List;

/** The small data types of the package. */
public final class Types {
    private Types() {
    }

    /**
     * A number with a standard deviation.
     *
     * @param value the value
     * @param stdDev the standard deviation (0 for an exact number)
     */
    public record Measured(double value, double stdDev) {
        /**
         * An exact number.
         *
         * @param value the value
         * @return the number with a standard deviation of 0
         */
        public static Measured exact(double value) {
            return new Measured(value, 0.0);
        }
    }

    /**
     * A warning of an uncertain result.
     *
     * @param kind {@code NearLimit} or {@code OutsideCalibration}
     * @param input the name of the input of the warning, or null
     */
    public record Warning(String kind, String input) {
    }

    /**
     * The result of a call with uncertain arguments.
     *
     * @param value the value
     * @param stdDev the standard deviation
     * @param warning the warning, or null
     */
    public record Uncertain(double value, double stdDev, Warning warning) {
    }

    /**
     * The result of a call with a correlation.
     *
     * @param value the value
     * @param stdDev the standard deviation
     * @param warning the warning, or null
     * @param gradient the derivative of the result for each input
     */
    public record Propagated(double value, double stdDev, Warning warning, double[] gradient) {
    }

    /**
     * One layer of clamped material.
     *
     * @param thickness the thickness in m
     * @param modulus the modulus in Pa
     */
    public record Layer(double thickness, double modulus) {
    }

    /**
     * One fillet weld.
     *
     * @param x1 the x of the first end in m
     * @param y1 the y of the first end in m
     * @param x2 the x of the second end in m
     * @param y2 the y of the second end in m
     * @param leg the leg in m
     */
    public record Weld(double x1, double y1, double x2, double y2, double leg) {
    }

    /**
     * The result of a batch call.
     *
     * @param values the values (NaN for an element with an error)
     * @param firstBadIndex the index of the first element with an error, or -1
     * @param firstBadKind the kind of that error, or null
     */
    public record BatchResult(double[] values, int firstBadIndex, String firstBadKind) {
    }

    /**
     * The description of one setting.
     *
     * @param key the key
     * @param unit the unit
     * @param citation the citation
     * @param locator the locator in the source
     * @param text the text
     * @param exact true when the default is an exact number
     */
    public record SettingInfo(String key, String unit, String citation, String locator, String text, boolean exact) {
    }

    /**
     * Names used in a list result.
     *
     * @param names the names
     */
    record Names(List<String> names) {
    }
}
