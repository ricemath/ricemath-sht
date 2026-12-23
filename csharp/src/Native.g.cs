// Made from capi/include/ricemath_sht.h: one struct and one import for each function.
#nullable enable
using System.Runtime.InteropServices;

namespace RiceMath.Sht;

internal static unsafe partial class Native
{
    internal const string Library = "ricemath_sht_capi";

    [StructLayout(LayoutKind.Sequential)]
    internal struct Detail
    {
        public int kind;
        public fixed byte argument[32];
        public fixed byte reason[128];
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct Slice
    {
        public void* ptr;
        public nuint len;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct NativeGrid
    {
        public int kind;
        public nuint count;
        public nuint longitudes;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct Complex
    {
        public double re;
        public double im;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct ComplexF32
    {
        public float re;
        public float im;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct ComplexVariance
    {
        public double re;
        public double im;
        public double covariance;
    }

    [StructLayout(LayoutKind.Sequential)]
    internal struct ComplexVarianceF32
    {
        public float re;
        public float im;
        public float covariance;
    }


    [StructLayout(LayoutKind.Sequential)]
    internal struct GaussLegendreRingsArgs
    {
        public Slice cosines;
        public Slice weights;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_gauss_legendre_rings")]
    internal static partial int GaussLegendreRings(GaussLegendreRingsArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct LegendreColumnArgs
    {
        public nuint m;
        public double cosine;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_legendre_column")]
    internal static partial int LegendreColumn(LegendreColumnArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct LegendreValueArgs
    {
        public nuint m;
        public nuint degree;
        public double x;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_legendre_value")]
    internal static partial int LegendreValue(LegendreValueArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct RingWeightsArgs
    {
        public NativeGrid rings;
        public Slice cosines;
        public Slice weights;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_ring_weights")]
    internal static partial int RingWeights(RingWeightsArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct CoefficientIndexArgs
    {
        public nuint top;
        public nuint l;
        public nuint m;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_coefficient_index")]
    internal static partial int CoefficientIndex(CoefficientIndexArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SynthesisAtArgs
    {
        public Slice coefficients;
        public nuint top;
        public double longitude;
        public double cosine;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_synthesis_at")]
    internal static partial int SynthesisAt(SynthesisAtArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SynthesisArgs
    {
        public Slice coefficients;
        public nuint top;
        public NativeGrid grid;
        public Slice map;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_synthesis")]
    internal static partial int Synthesis(SynthesisArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct AnalysisArgs
    {
        public Slice map;
        public NativeGrid grid;
        public nuint top;
        public Slice coefficients;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_analysis")]
    internal static partial int Analysis(AnalysisArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SynthesisUArgs
    {
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public NativeGrid grid;
        public Slice map;
        public Slice uncertainty;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_synthesis_u")]
    internal static partial int SynthesisU(SynthesisUArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct AnalysisUArgs
    {
        public Slice map;
        public Slice std_dev;
        public NativeGrid grid;
        public nuint top;
        public Slice coefficients;
        public Slice variance;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_analysis_u")]
    internal static partial int AnalysisU(AnalysisUArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct WignerDArgs
    {
        public nuint l;
        public double beta;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_wigner_d")]
    internal static partial int WignerD(WignerDArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct RotateArgs
    {
        public Slice coefficients;
        public nuint top;
        public double alpha;
        public double beta;
        public double gamma;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_rotate")]
    internal static partial int Rotate(RotateArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct RotateUArgs
    {
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public double alpha;
        public double beta;
        public double gamma;
        public Slice uncertainty;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_rotate_u")]
    internal static partial int RotateU(RotateUArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct PowerSpectrumArgs
    {
        public Slice coefficients;
        public nuint top;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_power_spectrum")]
    internal static partial int PowerSpectrum(PowerSpectrumArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct PowerSpectrumUArgs
    {
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public Slice @out;
        public Slice uncertainty;
        public Slice noise_bias;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_power_spectrum_u")]
    internal static partial int PowerSpectrumU(PowerSpectrumUArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SpinColumnArgs
    {
        public int spin;
        public int m;
        public double theta;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_spin_column")]
    internal static partial int SpinColumn(SpinColumnArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SpinValueArgs
    {
        public int spin;
        public int m;
        public nuint degree;
        public double theta;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_spin_value")]
    internal static partial int SpinValue(SpinValueArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct EqualAreaRingsArgs
    {
        public nuint n_side;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_equal_area_rings")]
    internal static partial int EqualAreaRings(EqualAreaRingsArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SpinScratchLenArgs
    {
        public nuint top;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_spin_scratch_len")]
    internal static partial int SpinScratchLen(SpinScratchLenArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct EqualAreaPixelsArgs
    {
        public nuint n_side;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_equal_area_pixels")]
    internal static partial int EqualAreaPixels(EqualAreaPixelsArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SpinCoefficientIndexArgs
    {
        public nuint top;
        public nuint l;
        public int m;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_spin_coefficient_index")]
    internal static partial int SpinCoefficientIndex(SpinCoefficientIndexArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SpinSynthesisArgs
    {
        public int spin;
        public Slice coefficients;
        public nuint top;
        public nuint n_side;
        public Slice map;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_spin_synthesis")]
    internal static partial int SpinSynthesis(SpinSynthesisArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SpinAnalysisArgs
    {
        public int spin;
        public Slice map;
        public nuint n_side;
        public nuint top;
        public Slice coefficients;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_spin_analysis")]
    internal static partial int SpinAnalysis(SpinAnalysisArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SpinAnalysisRefinedArgs
    {
        public int spin;
        public Slice map;
        public nuint n_side;
        public nuint top;
        public nuint iterations;
        public Slice coefficients;
        public Slice residual;
        public Slice delta;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_spin_analysis_refined")]
    internal static partial int SpinAnalysisRefined(SpinAnalysisRefinedArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SpinSynthesisUArgs
    {
        public int spin;
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public nuint n_side;
        public Slice map;
        public Slice variance;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_spin_synthesis_u")]
    internal static partial int SpinSynthesisU(SpinSynthesisUArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SpinAnalysisUArgs
    {
        public int spin;
        public Slice map;
        public Slice std_dev;
        public nuint n_side;
        public nuint top;
        public Slice coefficients;
        public Slice variance;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_spin_analysis_u")]
    internal static partial int SpinAnalysisU(SpinAnalysisUArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct PolarArgs
    {
        public Complex value;
        public ComplexVariance variance;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_polar")]
    internal static partial int Polar(PolarArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GridScratchLenArgs
    {
        public NativeGrid grid;
        public nuint top;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_grid_scratch_len")]
    internal static partial int GridScratchLen(GridScratchLenArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GaussLegendreRingsF32Args
    {
        public Slice cosines;
        public Slice weights;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_gauss_legendre_rings_f32")]
    internal static partial int GaussLegendreRingsF32(GaussLegendreRingsF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct LegendreColumnF32Args
    {
        public nuint m;
        public float cosine;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_legendre_column_f32")]
    internal static partial int LegendreColumnF32(LegendreColumnF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct LegendreValueF32Args
    {
        public nuint m;
        public nuint degree;
        public float x;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_legendre_value_f32")]
    internal static partial int LegendreValueF32(LegendreValueF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct RingWeightsF32Args
    {
        public NativeGrid rings;
        public Slice cosines;
        public Slice weights;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_ring_weights_f32")]
    internal static partial int RingWeightsF32(RingWeightsF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct CoefficientIndexF32Args
    {
        public nuint top;
        public nuint l;
        public nuint m;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_coefficient_index_f32")]
    internal static partial int CoefficientIndexF32(CoefficientIndexF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SynthesisAtF32Args
    {
        public Slice coefficients;
        public nuint top;
        public float longitude;
        public float cosine;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_synthesis_at_f32")]
    internal static partial int SynthesisAtF32(SynthesisAtF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SynthesisF32Args
    {
        public Slice coefficients;
        public nuint top;
        public NativeGrid grid;
        public Slice map;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_synthesis_f32")]
    internal static partial int SynthesisF32(SynthesisF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct AnalysisF32Args
    {
        public Slice map;
        public NativeGrid grid;
        public nuint top;
        public Slice coefficients;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_analysis_f32")]
    internal static partial int AnalysisF32(AnalysisF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SynthesisUF32Args
    {
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public NativeGrid grid;
        public Slice map;
        public Slice uncertainty;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_synthesis_u_f32")]
    internal static partial int SynthesisUF32(SynthesisUF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct AnalysisUF32Args
    {
        public Slice map;
        public Slice std_dev;
        public NativeGrid grid;
        public nuint top;
        public Slice coefficients;
        public Slice variance;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_analysis_u_f32")]
    internal static partial int AnalysisUF32(AnalysisUF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct WignerDF32Args
    {
        public nuint l;
        public float beta;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_wigner_d_f32")]
    internal static partial int WignerDF32(WignerDF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct RotateF32Args
    {
        public Slice coefficients;
        public nuint top;
        public float alpha;
        public float beta;
        public float gamma;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_rotate_f32")]
    internal static partial int RotateF32(RotateF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct RotateUF32Args
    {
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public float alpha;
        public float beta;
        public float gamma;
        public Slice uncertainty;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_rotate_u_f32")]
    internal static partial int RotateUF32(RotateUF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct PowerSpectrumF32Args
    {
        public Slice coefficients;
        public nuint top;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_power_spectrum_f32")]
    internal static partial int PowerSpectrumF32(PowerSpectrumF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct PowerSpectrumUF32Args
    {
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public Slice @out;
        public Slice uncertainty;
        public Slice noise_bias;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_power_spectrum_u_f32")]
    internal static partial int PowerSpectrumUF32(PowerSpectrumUF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SpinColumnF32Args
    {
        public int spin;
        public int m;
        public float theta;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_spin_column_f32")]
    internal static partial int SpinColumnF32(SpinColumnF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SpinValueF32Args
    {
        public int spin;
        public int m;
        public nuint degree;
        public float theta;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_spin_value_f32")]
    internal static partial int SpinValueF32(SpinValueF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct EqualAreaRingsF32Args
    {
        public nuint n_side;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_equal_area_rings_f32")]
    internal static partial int EqualAreaRingsF32(EqualAreaRingsF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SpinScratchLenF32Args
    {
        public nuint top;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_spin_scratch_len_f32")]
    internal static partial int SpinScratchLenF32(SpinScratchLenF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct EqualAreaPixelsF32Args
    {
        public nuint n_side;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_equal_area_pixels_f32")]
    internal static partial int EqualAreaPixelsF32(EqualAreaPixelsF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SpinCoefficientIndexF32Args
    {
        public nuint top;
        public nuint l;
        public int m;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_spin_coefficient_index_f32")]
    internal static partial int SpinCoefficientIndexF32(SpinCoefficientIndexF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SpinSynthesisF32Args
    {
        public int spin;
        public Slice coefficients;
        public nuint top;
        public nuint n_side;
        public Slice map;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_spin_synthesis_f32")]
    internal static partial int SpinSynthesisF32(SpinSynthesisF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SpinAnalysisF32Args
    {
        public int spin;
        public Slice map;
        public nuint n_side;
        public nuint top;
        public Slice coefficients;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_spin_analysis_f32")]
    internal static partial int SpinAnalysisF32(SpinAnalysisF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SpinAnalysisRefinedF32Args
    {
        public int spin;
        public Slice map;
        public nuint n_side;
        public nuint top;
        public nuint iterations;
        public Slice coefficients;
        public Slice residual;
        public Slice delta;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_spin_analysis_refined_f32")]
    internal static partial int SpinAnalysisRefinedF32(SpinAnalysisRefinedF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SpinSynthesisUF32Args
    {
        public int spin;
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public nuint n_side;
        public Slice map;
        public Slice variance;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_spin_synthesis_u_f32")]
    internal static partial int SpinSynthesisUF32(SpinSynthesisUF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct SpinAnalysisUF32Args
    {
        public int spin;
        public Slice map;
        public Slice std_dev;
        public nuint n_side;
        public nuint top;
        public Slice coefficients;
        public Slice variance;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_spin_analysis_u_f32")]
    internal static partial int SpinAnalysisUF32(SpinAnalysisUF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct PolarF32Args
    {
        public ComplexF32 value;
        public ComplexVarianceF32 variance;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_polar_f32")]
    internal static partial int PolarF32(PolarF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GridScratchLenF32Args
    {
        public NativeGrid grid;
        public nuint top;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_grid_scratch_len_f32")]
    internal static partial int GridScratchLenF32(GridScratchLenF32Args args, Detail* detail);
}
