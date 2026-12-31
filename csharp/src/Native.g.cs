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

    [StructLayout(LayoutKind.Sequential)]
    internal struct VectorWorkLenArgs
    {
        public nuint top;
        public nuint n_side;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_vector_work_len")]
    internal static partial int VectorWorkLen(VectorWorkLenArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct VectorSynthesisArgs
    {
        public Slice gradient;
        public Slice curl;
        public nuint top;
        public double radius;
        public nuint n_side;
        public Slice north;
        public Slice east;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_vector_synthesis")]
    internal static partial int VectorSynthesis(VectorSynthesisArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GradientFieldArgs
    {
        public Slice coefficients;
        public nuint top;
        public double radius;
        public nuint n_side;
        public Slice north;
        public Slice east;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_gradient_field")]
    internal static partial int GradientField(GradientFieldArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct VectorAnalysisArgs
    {
        public Slice north;
        public Slice east;
        public nuint n_side;
        public nuint top;
        public double radius;
        public nuint iterations;
        public Slice gradient;
        public Slice curl;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_vector_analysis")]
    internal static partial int VectorAnalysis(VectorAnalysisArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct DivergenceArgs
    {
        public Slice north;
        public Slice east;
        public nuint n_side;
        public nuint top;
        public double radius;
        public nuint iterations;
        public Slice @out;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_divergence")]
    internal static partial int Divergence(DivergenceArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct VerticalCurlArgs
    {
        public Slice north;
        public Slice east;
        public nuint n_side;
        public nuint top;
        public double radius;
        public nuint iterations;
        public Slice @out;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_vertical_curl")]
    internal static partial int VerticalCurl(VerticalCurlArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct LaplacianArgs
    {
        public Slice coefficients;
        public nuint top;
        public double radius;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_laplacian")]
    internal static partial int Laplacian(LaplacianArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct InverseLaplacianArgs
    {
        public Slice coefficients;
        public nuint top;
        public double radius;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_inverse_laplacian")]
    internal static partial int InverseLaplacian(InverseLaplacianArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GaussianSmoothArgs
    {
        public Slice coefficients;
        public nuint top;
        public double radius;
        public double sigma;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_gaussian_smooth")]
    internal static partial int GaussianSmooth(GaussianSmoothArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct LaplacianUArgs
    {
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public double radius;
        public Slice uncertainty;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_laplacian_u")]
    internal static partial int LaplacianU(LaplacianUArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct InverseLaplacianUArgs
    {
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public double radius;
        public Slice uncertainty;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_inverse_laplacian_u")]
    internal static partial int InverseLaplacianU(InverseLaplacianUArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GaussianSmoothUArgs
    {
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public double radius;
        public double sigma;
        public Slice uncertainty;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_gaussian_smooth_u")]
    internal static partial int GaussianSmoothU(GaussianSmoothUArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct Wigner3jArgs
    {
        public nuint j1;
        public nuint j2;
        public nuint j3;
        public nint m1;
        public nint m2;
        public nint m3;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_wigner_3j")]
    internal static partial int Wigner3j(Wigner3jArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct Wigner3jRangeArgs
    {
        public nuint j1;
        public nuint j2;
        public nint m1;
        public nint m2;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_wigner_3j_range")]
    internal static partial int Wigner3jRange(Wigner3jRangeArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct Wigner3jAllArgs
    {
        public nuint j1;
        public nuint j2;
        public nint m1;
        public nint m2;
        public Slice @out;
        public Slice first;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_wigner_3j_all")]
    internal static partial int Wigner3jAll(Wigner3jAllArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct ClebschGordanArgs
    {
        public nuint j1;
        public nint m1;
        public nuint j2;
        public nint m2;
        public nuint j;
        public nint m;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_clebsch_gordan")]
    internal static partial int ClebschGordan(ClebschGordanArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GauntArgs
    {
        public nuint l1;
        public nuint l2;
        public nuint l3;
        public nint m1;
        public nint m2;
        public nint m3;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_gaunt")]
    internal static partial int Gaunt(GauntArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct MaskCouplingArgs
    {
        public Slice w;
        public nuint top;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_mask_coupling")]
    internal static partial int MaskCoupling(MaskCouplingArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct BinMatrixArgs
    {
        public Slice m;
        public nuint top;
        public Slice edges;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_bin_matrix")]
    internal static partial int BinMatrix(BinMatrixArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct BinSpectrumArgs
    {
        public Slice c;
        public Slice edges;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_bin_spectrum")]
    internal static partial int BinSpectrum(BinSpectrumArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct DecoupleWorkLenArgs
    {
        public nuint n;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_decouple_work_len")]
    internal static partial int DecoupleWorkLen(DecoupleWorkLenArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct DecoupleArgs
    {
        public Slice k;
        public nuint n;
        public Slice c;
        public Slice work;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_decouple")]
    internal static partial int Decouple(DecoupleArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct DecoupleUArgs
    {
        public Slice k;
        public nuint n;
        public Slice c;
        public Slice std_dev;
        public Slice work;
        public Slice @out;
        public Slice uncertainty;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_decouple_u")]
    internal static partial int DecoupleU(DecoupleUArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct ApodisedCapArgs
    {
        public double theta;
        public double radius;
        public double width;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_apodised_cap")]
    internal static partial int ApodisedCap(ApodisedCapArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct ApodisedCapWorkLenArgs
    {
        public nuint top;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_apodised_cap_work_len")]
    internal static partial int ApodisedCapWorkLen(ApodisedCapWorkLenArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct ApodisedCapSpectrumArgs
    {
        public double radius;
        public double width;
        public nuint top;
        public Slice work;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_apodised_cap_spectrum")]
    internal static partial int ApodisedCapSpectrum(ApodisedCapSpectrumArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct VectorWorkLenF32Args
    {
        public nuint top;
        public nuint n_side;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_vector_work_len_f32")]
    internal static partial int VectorWorkLenF32(VectorWorkLenF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct VectorSynthesisF32Args
    {
        public Slice gradient;
        public Slice curl;
        public nuint top;
        public float radius;
        public nuint n_side;
        public Slice north;
        public Slice east;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_vector_synthesis_f32")]
    internal static partial int VectorSynthesisF32(VectorSynthesisF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GradientFieldF32Args
    {
        public Slice coefficients;
        public nuint top;
        public float radius;
        public nuint n_side;
        public Slice north;
        public Slice east;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_gradient_field_f32")]
    internal static partial int GradientFieldF32(GradientFieldF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct VectorAnalysisF32Args
    {
        public Slice north;
        public Slice east;
        public nuint n_side;
        public nuint top;
        public float radius;
        public nuint iterations;
        public Slice gradient;
        public Slice curl;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_vector_analysis_f32")]
    internal static partial int VectorAnalysisF32(VectorAnalysisF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct DivergenceF32Args
    {
        public Slice north;
        public Slice east;
        public nuint n_side;
        public nuint top;
        public float radius;
        public nuint iterations;
        public Slice @out;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_divergence_f32")]
    internal static partial int DivergenceF32(DivergenceF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct VerticalCurlF32Args
    {
        public Slice north;
        public Slice east;
        public nuint n_side;
        public nuint top;
        public float radius;
        public nuint iterations;
        public Slice @out;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_vertical_curl_f32")]
    internal static partial int VerticalCurlF32(VerticalCurlF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct LaplacianF32Args
    {
        public Slice coefficients;
        public nuint top;
        public float radius;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_laplacian_f32")]
    internal static partial int LaplacianF32(LaplacianF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct InverseLaplacianF32Args
    {
        public Slice coefficients;
        public nuint top;
        public float radius;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_inverse_laplacian_f32")]
    internal static partial int InverseLaplacianF32(InverseLaplacianF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GaussianSmoothF32Args
    {
        public Slice coefficients;
        public nuint top;
        public float radius;
        public float sigma;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_gaussian_smooth_f32")]
    internal static partial int GaussianSmoothF32(GaussianSmoothF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct LaplacianUF32Args
    {
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public float radius;
        public Slice uncertainty;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_laplacian_u_f32")]
    internal static partial int LaplacianUF32(LaplacianUF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct InverseLaplacianUF32Args
    {
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public float radius;
        public Slice uncertainty;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_inverse_laplacian_u_f32")]
    internal static partial int InverseLaplacianUF32(InverseLaplacianUF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GaussianSmoothUF32Args
    {
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public float radius;
        public float sigma;
        public Slice uncertainty;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_gaussian_smooth_u_f32")]
    internal static partial int GaussianSmoothUF32(GaussianSmoothUF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct Wigner3jF32Args
    {
        public nuint j1;
        public nuint j2;
        public nuint j3;
        public nint m1;
        public nint m2;
        public nint m3;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_wigner_3j_f32")]
    internal static partial int Wigner3jF32(Wigner3jF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct Wigner3jRangeF32Args
    {
        public nuint j1;
        public nuint j2;
        public nint m1;
        public nint m2;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_wigner_3j_range_f32")]
    internal static partial int Wigner3jRangeF32(Wigner3jRangeF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct Wigner3jAllF32Args
    {
        public nuint j1;
        public nuint j2;
        public nint m1;
        public nint m2;
        public Slice @out;
        public Slice first;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_wigner_3j_all_f32")]
    internal static partial int Wigner3jAllF32(Wigner3jAllF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct ClebschGordanF32Args
    {
        public nuint j1;
        public nint m1;
        public nuint j2;
        public nint m2;
        public nuint j;
        public nint m;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_clebsch_gordan_f32")]
    internal static partial int ClebschGordanF32(ClebschGordanF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GauntF32Args
    {
        public nuint l1;
        public nuint l2;
        public nuint l3;
        public nint m1;
        public nint m2;
        public nint m3;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_gaunt_f32")]
    internal static partial int GauntF32(GauntF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct MaskCouplingF32Args
    {
        public Slice w;
        public nuint top;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_mask_coupling_f32")]
    internal static partial int MaskCouplingF32(MaskCouplingF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct BinMatrixF32Args
    {
        public Slice m;
        public nuint top;
        public Slice edges;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_bin_matrix_f32")]
    internal static partial int BinMatrixF32(BinMatrixF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct BinSpectrumF32Args
    {
        public Slice c;
        public Slice edges;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_bin_spectrum_f32")]
    internal static partial int BinSpectrumF32(BinSpectrumF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct DecoupleWorkLenF32Args
    {
        public nuint n;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_decouple_work_len_f32")]
    internal static partial int DecoupleWorkLenF32(DecoupleWorkLenF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct DecoupleF32Args
    {
        public Slice k;
        public nuint n;
        public Slice c;
        public Slice work;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_decouple_f32")]
    internal static partial int DecoupleF32(DecoupleF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct DecoupleUF32Args
    {
        public Slice k;
        public nuint n;
        public Slice c;
        public Slice std_dev;
        public Slice work;
        public Slice @out;
        public Slice uncertainty;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_decouple_u_f32")]
    internal static partial int DecoupleUF32(DecoupleUF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct ApodisedCapF32Args
    {
        public float theta;
        public float radius;
        public float width;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_apodised_cap_f32")]
    internal static partial int ApodisedCapF32(ApodisedCapF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct ApodisedCapWorkLenF32Args
    {
        public nuint top;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_apodised_cap_work_len_f32")]
    internal static partial int ApodisedCapWorkLenF32(ApodisedCapWorkLenF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct ApodisedCapSpectrumF32Args
    {
        public float radius;
        public float width;
        public nuint top;
        public Slice work;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_apodised_cap_spectrum_f32")]
    internal static partial int ApodisedCapSpectrumF32(ApodisedCapSpectrumF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct VectorWorkLenArgs
    {
        public nuint top;
        public nuint n_side;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_vector_work_len")]
    internal static partial int VectorWorkLen(VectorWorkLenArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct VectorSynthesisArgs
    {
        public Slice gradient;
        public Slice curl;
        public nuint top;
        public double radius;
        public nuint n_side;
        public Slice north;
        public Slice east;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_vector_synthesis")]
    internal static partial int VectorSynthesis(VectorSynthesisArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GradientFieldArgs
    {
        public Slice coefficients;
        public nuint top;
        public double radius;
        public nuint n_side;
        public Slice north;
        public Slice east;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_gradient_field")]
    internal static partial int GradientField(GradientFieldArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct VectorAnalysisArgs
    {
        public Slice north;
        public Slice east;
        public nuint n_side;
        public nuint top;
        public double radius;
        public nuint iterations;
        public Slice gradient;
        public Slice curl;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_vector_analysis")]
    internal static partial int VectorAnalysis(VectorAnalysisArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct DivergenceArgs
    {
        public Slice north;
        public Slice east;
        public nuint n_side;
        public nuint top;
        public double radius;
        public nuint iterations;
        public Slice @out;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_divergence")]
    internal static partial int Divergence(DivergenceArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct VerticalCurlArgs
    {
        public Slice north;
        public Slice east;
        public nuint n_side;
        public nuint top;
        public double radius;
        public nuint iterations;
        public Slice @out;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_vertical_curl")]
    internal static partial int VerticalCurl(VerticalCurlArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct LaplacianArgs
    {
        public Slice coefficients;
        public nuint top;
        public double radius;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_laplacian")]
    internal static partial int Laplacian(LaplacianArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct InverseLaplacianArgs
    {
        public Slice coefficients;
        public nuint top;
        public double radius;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_inverse_laplacian")]
    internal static partial int InverseLaplacian(InverseLaplacianArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GaussianSmoothArgs
    {
        public Slice coefficients;
        public nuint top;
        public double radius;
        public double sigma;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_gaussian_smooth")]
    internal static partial int GaussianSmooth(GaussianSmoothArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct LaplacianUArgs
    {
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public double radius;
        public Slice uncertainty;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_laplacian_u")]
    internal static partial int LaplacianU(LaplacianUArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct InverseLaplacianUArgs
    {
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public double radius;
        public Slice uncertainty;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_inverse_laplacian_u")]
    internal static partial int InverseLaplacianU(InverseLaplacianUArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GaussianSmoothUArgs
    {
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public double radius;
        public double sigma;
        public Slice uncertainty;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_gaussian_smooth_u")]
    internal static partial int GaussianSmoothU(GaussianSmoothUArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct Wigner3jArgs
    {
        public nuint j1;
        public nuint j2;
        public nuint j3;
        public nint m1;
        public nint m2;
        public nint m3;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_wigner_3j")]
    internal static partial int Wigner3j(Wigner3jArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct Wigner3jRangeArgs
    {
        public nuint j1;
        public nuint j2;
        public nint m1;
        public nint m2;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_wigner_3j_range")]
    internal static partial int Wigner3jRange(Wigner3jRangeArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct Wigner3jAllArgs
    {
        public nuint j1;
        public nuint j2;
        public nint m1;
        public nint m2;
        public Slice @out;
        public Slice first;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_wigner_3j_all")]
    internal static partial int Wigner3jAll(Wigner3jAllArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct ClebschGordanArgs
    {
        public nuint j1;
        public nint m1;
        public nuint j2;
        public nint m2;
        public nuint j;
        public nint m;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_clebsch_gordan")]
    internal static partial int ClebschGordan(ClebschGordanArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GauntArgs
    {
        public nuint l1;
        public nuint l2;
        public nuint l3;
        public nint m1;
        public nint m2;
        public nint m3;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_gaunt")]
    internal static partial int Gaunt(GauntArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct MaskCouplingArgs
    {
        public Slice w;
        public nuint top;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_mask_coupling")]
    internal static partial int MaskCoupling(MaskCouplingArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct BinMatrixArgs
    {
        public Slice m;
        public nuint top;
        public Slice edges;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_bin_matrix")]
    internal static partial int BinMatrix(BinMatrixArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct BinSpectrumArgs
    {
        public Slice c;
        public Slice edges;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_bin_spectrum")]
    internal static partial int BinSpectrum(BinSpectrumArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct DecoupleWorkLenArgs
    {
        public nuint n;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_decouple_work_len")]
    internal static partial int DecoupleWorkLen(DecoupleWorkLenArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct DecoupleArgs
    {
        public Slice k;
        public nuint n;
        public Slice c;
        public Slice work;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_decouple")]
    internal static partial int Decouple(DecoupleArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct DecoupleUArgs
    {
        public Slice k;
        public nuint n;
        public Slice c;
        public Slice std_dev;
        public Slice work;
        public Slice @out;
        public Slice uncertainty;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_decouple_u")]
    internal static partial int DecoupleU(DecoupleUArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct ApodisedCapArgs
    {
        public double theta;
        public double radius;
        public double width;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_apodised_cap")]
    internal static partial int ApodisedCap(ApodisedCapArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct ApodisedCapWorkLenArgs
    {
        public nuint top;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_apodised_cap_work_len")]
    internal static partial int ApodisedCapWorkLen(ApodisedCapWorkLenArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct ApodisedCapSpectrumArgs
    {
        public double radius;
        public double width;
        public nuint top;
        public Slice work;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_apodised_cap_spectrum")]
    internal static partial int ApodisedCapSpectrum(ApodisedCapSpectrumArgs args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct VectorWorkLenF32Args
    {
        public nuint top;
        public nuint n_side;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_vector_work_len_f32")]
    internal static partial int VectorWorkLenF32(VectorWorkLenF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct VectorSynthesisF32Args
    {
        public Slice gradient;
        public Slice curl;
        public nuint top;
        public float radius;
        public nuint n_side;
        public Slice north;
        public Slice east;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_vector_synthesis_f32")]
    internal static partial int VectorSynthesisF32(VectorSynthesisF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GradientFieldF32Args
    {
        public Slice coefficients;
        public nuint top;
        public float radius;
        public nuint n_side;
        public Slice north;
        public Slice east;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_gradient_field_f32")]
    internal static partial int GradientFieldF32(GradientFieldF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct VectorAnalysisF32Args
    {
        public Slice north;
        public Slice east;
        public nuint n_side;
        public nuint top;
        public float radius;
        public nuint iterations;
        public Slice gradient;
        public Slice curl;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_vector_analysis_f32")]
    internal static partial int VectorAnalysisF32(VectorAnalysisF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct DivergenceF32Args
    {
        public Slice north;
        public Slice east;
        public nuint n_side;
        public nuint top;
        public float radius;
        public nuint iterations;
        public Slice @out;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_divergence_f32")]
    internal static partial int DivergenceF32(DivergenceF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct VerticalCurlF32Args
    {
        public Slice north;
        public Slice east;
        public nuint n_side;
        public nuint top;
        public float radius;
        public nuint iterations;
        public Slice @out;
        public Slice work;
        public Slice scratch;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_vertical_curl_f32")]
    internal static partial int VerticalCurlF32(VerticalCurlF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct LaplacianF32Args
    {
        public Slice coefficients;
        public nuint top;
        public float radius;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_laplacian_f32")]
    internal static partial int LaplacianF32(LaplacianF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct InverseLaplacianF32Args
    {
        public Slice coefficients;
        public nuint top;
        public float radius;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_inverse_laplacian_f32")]
    internal static partial int InverseLaplacianF32(InverseLaplacianF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GaussianSmoothF32Args
    {
        public Slice coefficients;
        public nuint top;
        public float radius;
        public float sigma;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_gaussian_smooth_f32")]
    internal static partial int GaussianSmoothF32(GaussianSmoothF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct LaplacianUF32Args
    {
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public float radius;
        public Slice uncertainty;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_laplacian_u_f32")]
    internal static partial int LaplacianUF32(LaplacianUF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct InverseLaplacianUF32Args
    {
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public float radius;
        public Slice uncertainty;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_inverse_laplacian_u_f32")]
    internal static partial int InverseLaplacianUF32(InverseLaplacianUF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GaussianSmoothUF32Args
    {
        public Slice coefficients;
        public Slice std_dev;
        public nuint top;
        public float radius;
        public float sigma;
        public Slice uncertainty;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_gaussian_smooth_u_f32")]
    internal static partial int GaussianSmoothUF32(GaussianSmoothUF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct Wigner3jF32Args
    {
        public nuint j1;
        public nuint j2;
        public nuint j3;
        public nint m1;
        public nint m2;
        public nint m3;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_wigner_3j_f32")]
    internal static partial int Wigner3jF32(Wigner3jF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct Wigner3jRangeF32Args
    {
        public nuint j1;
        public nuint j2;
        public nint m1;
        public nint m2;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_wigner_3j_range_f32")]
    internal static partial int Wigner3jRangeF32(Wigner3jRangeF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct Wigner3jAllF32Args
    {
        public nuint j1;
        public nuint j2;
        public nint m1;
        public nint m2;
        public Slice @out;
        public Slice first;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_wigner_3j_all_f32")]
    internal static partial int Wigner3jAllF32(Wigner3jAllF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct ClebschGordanF32Args
    {
        public nuint j1;
        public nint m1;
        public nuint j2;
        public nint m2;
        public nuint j;
        public nint m;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_clebsch_gordan_f32")]
    internal static partial int ClebschGordanF32(ClebschGordanF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct GauntF32Args
    {
        public nuint l1;
        public nuint l2;
        public nuint l3;
        public nint m1;
        public nint m2;
        public nint m3;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_gaunt_f32")]
    internal static partial int GauntF32(GauntF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct MaskCouplingF32Args
    {
        public Slice w;
        public nuint top;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_mask_coupling_f32")]
    internal static partial int MaskCouplingF32(MaskCouplingF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct BinMatrixF32Args
    {
        public Slice m;
        public nuint top;
        public Slice edges;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_bin_matrix_f32")]
    internal static partial int BinMatrixF32(BinMatrixF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct BinSpectrumF32Args
    {
        public Slice c;
        public Slice edges;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_bin_spectrum_f32")]
    internal static partial int BinSpectrumF32(BinSpectrumF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct DecoupleWorkLenF32Args
    {
        public nuint n;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_decouple_work_len_f32")]
    internal static partial int DecoupleWorkLenF32(DecoupleWorkLenF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct DecoupleF32Args
    {
        public Slice k;
        public nuint n;
        public Slice c;
        public Slice work;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_decouple_f32")]
    internal static partial int DecoupleF32(DecoupleF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct DecoupleUF32Args
    {
        public Slice k;
        public nuint n;
        public Slice c;
        public Slice std_dev;
        public Slice work;
        public Slice @out;
        public Slice uncertainty;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_decouple_u_f32")]
    internal static partial int DecoupleUF32(DecoupleUF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct ApodisedCapF32Args
    {
        public float theta;
        public float radius;
        public float width;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_apodised_cap_f32")]
    internal static partial int ApodisedCapF32(ApodisedCapF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct ApodisedCapWorkLenF32Args
    {
        public nuint top;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_apodised_cap_work_len_f32")]
    internal static partial int ApodisedCapWorkLenF32(ApodisedCapWorkLenF32Args args, Detail* detail);

    [StructLayout(LayoutKind.Sequential)]
    internal struct ApodisedCapSpectrumF32Args
    {
        public float radius;
        public float width;
        public nuint top;
        public Slice work;
        public Slice @out;
    }

    [LibraryImport(Library, EntryPoint = "rm_sht_apodised_cap_spectrum_f32")]
    internal static partial int ApodisedCapSpectrumF32(ApodisedCapSpectrumF32Args args, Detail* detail);
}
