package com.ricemath.sht;

/**
 * A ring grid for real maps.
 *
 * @param family the ring family
 * @param count the number of rings
 * @param longitudes the number of samples on each ring; ring weights ignore it
 */
public record Grid(Family family, int count, int longitudes) {
    /** The ring family. */
    public enum Family {
        /** Gauss-Legendre rings. */
        GAUSS_LEGENDRE,
        /** Clenshaw-Curtis rings. */
        CLENSHAW_CURTIS,
        /** Fejer rings. */
        FEJER,
        /** Driscoll-Healy rings. */
        DRISCOLL_HEALY
    }
}
