# ricemath-sht for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-sht/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sht/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sht/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sht/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sht/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-sht/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sht/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sht/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sht/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-sht/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-sht/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sht/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sht/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sht/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-sht/blob/main/docs/pages/under-construction.md#vb)

This library turns a map on a sphere, such as a map of the sky or of the Earth, into a short list of smooth wave patterns, and turns the patterns back into a map. It can also rotate the patterns, measure their power, work with spin fields, and carry measurement errors through each step. The Alire crate `ricemath_sht` is a native Ada 2022 port of the Rust crate. For the long explanation of the words, see [functions.md](pages/functions.md).

## Install

- Crate name: `ricemath_sht`. Root package: `Ricemath_Sht`.
- You need an Ada 2022 compiler (GNAT) and `gprbuild`. The library has no other dependency.
- The crate is not in the Alire index yet. Make a copy of this repository first.
- With Alire, use the copy: in your project run `alr with ricemath_sht --use=<path of the copy>/ada`. The name `ricemath_sht` is the crate name in `ada/alire.toml`.
- With `gprbuild`, add the project file to your own project file: `with "<path of the copy>/ada/ricemath_sht.gpr";`.

## Quick start

The first part writes three Legendre values. The second part shows a refused input. An error is a value in the argument `Status`. It is not an exception. The code is the file `ada/examples/ricemath_example.adb`. An AUnit test keeps the code and the output equal to this page. Build and run the program with `gprbuild -P ada/examples/ricemath_example.gpr`.

```ada
with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Sht;
with Ricemath_Sht.Legendre;

package body Ricemath_Example is

   package Legendre is new Ricemath_Sht.Legendre (Long_Float);

   function Fixed (Item : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, Item, Aft => 10, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Fixed;

   function Run return String is
      use type Ricemath_Sht.Error_Kind;
      New_Line : constant Character := Ada.Characters.Latin_1.LF;
      Values   : Legendre.Real_Array (0 .. 4);
      Refused  : Legendre.Real_Array (0 .. 3);
      Status   : Ricemath_Sht.Error;
   begin
      Legendre.Column (0, 0.0, Values, Status);
      if Status.Kind /= Ricemath_Sht.Ok then
         return "error: " & Ricemath_Sht.Message (Status) & New_Line;
      end if;
      declare
         Success : constant String :=
           "degree 0: "
           & Fixed (Values (0))
           & New_Line
           & "degree 2: "
           & Fixed (Values (2))
           & New_Line
           & "degree 4: "
           & Fixed (Values (4))
           & New_Line;
      begin
         Legendre.Column (0, 2.0, Refused, Status);
         return
           Success
           & "error kind: "
           & Ricemath_Sht.Error_Kind'Image (Status.Kind)
           & New_Line
           & "text: "
           & Ricemath_Sht.Message (Status)
           & New_Line;
      end;
   end Run;

end Ricemath_Example;
```

<!-- expected output of ada/examples/ricemath_example.adb -->

```text
degree 0: 0.2820947918
degree 2: -0.3153915653
degree 4: 0.3173566407
error kind: INVALID_INPUT
text: cosine: must be finite and in [-1, 1]
```

## Functions

Each function of the Rust crate is a procedure of a generic package. The generic parameter is `type Real is digits <>`. Use `Float` or `Long_Float`. The packages are `Ricemath_Sht.Legendre`, `.Quadrature`, `.Rings_Api`, `.Uncertainty`, `.Rotation`, `.Spin`, `.Wigner_3J`, `.Masked` and `.Vector`. Make an instance, for example `package L is new Ricemath_Sht.Legendre (Long_Float);`. Each procedure gives its error in the last argument `Status`, a value of type `Error`. `Status.Kind = Ok` means no error. A procedure that gets bad input leaves its output unchanged. All angles are in radians. All values have no unit unless the table says so. Arrays are read from their first index.

The examples use `Long_Float`, the instances `L`, `Q`, `R`, `U`, `W` and `S` of the six packages, a variable `Status : Error`, and the procedure `P (X)`. `P` writes `X` with 10 digits after the point: `Ada.Long_Float_Text_IO.Put (X, Fore => 1, Aft => 10, Exp => 0)`. In each example, the text block after the code is the printed output.

| Rust name | Ada name | Use |
| --- | --- | --- |
| `Error` text | `To_Text`, `Image`, `Invalid_Input_Error`, `Length_Error`, `Overflow_Error`, `Message` | Build and show errors |
| `legendre_column` | `Legendre.Column` | Legendre functions of one order |
| `legendre_value` | `Legendre.Value` | One Legendre function |
| `gauss_legendre_rings` | `Quadrature.Gauss_Legendre_Rings` | Gauss-Legendre cosines and weights |
| `ring_weights` | `Rings_Api.Ring_Weights` | Cosines and weights of any ring family |
| `polar` | `Uncertainty.Polar` | Amplitude and phase with uncertainties |
| `wigner_d` | `Rotation.Wigner_D` | Wigner d matrix |
| `rotate` | `Rotation.Rotate` | Rotate the coefficients |
| `rotate_u` | `Rotation.Rotate_U` | Rotation with uncertainty |
| `power_spectrum` | `Rotation.Power_Spectrum` | Power of each degree |
| `power_spectrum_u` | `Rotation.Power_Spectrum_U` | Power with uncertainty |
| `spin_column` | `Spin.Spin_Column` | Spin functions of one order |
| `spin_value` | `Spin.Spin_Value` | One spin function |
| `equal_area_rings` | `Spin.Equal_Area_Rings` | Cosines of the equal-area rings |
| `spin_scratch_len` | `Spin.Spin_Scratch_Len` | Work buffer size of spin transforms |
| `equal_area_pixels` | `Spin.Equal_Area_Pixels` | Pixel count of the equal-area grid |
| `spin_coefficient_index` | `Spin.Spin_Coefficient_Index` | Place of one spin coefficient |
| `spin_synthesis` | `Spin.Spin_Synthesis` | Spin map from coefficients |
| `spin_analysis` | `Spin.Spin_Analysis` | Spin coefficients from a map |
| `spin_analysis_refined` | `Spin.Spin_Analysis_Refined` | Analysis with refinement steps |
| `spin_synthesis_u` | `Spin.Spin_Synthesis_U` | Spin synthesis with uncertainty |
| `spin_analysis_u` | `Spin.Spin_Analysis_U` | Spin analysis with uncertainty |
| `wigner_3j` | `Wigner_3J.Wigner_3J` | One Wigner 3j symbol |
| `wigner_3j_range` | `Wigner_3J.Wigner_3J_Range` | First j3 and count of a family |
| `wigner_3j_all` | `Wigner_3J.Wigner_3J_All` | All symbols of a family |
| `clebsch_gordan` | `Wigner_3J.Clebsch_Gordan` | One Clebsch-Gordan coefficient |
| `gaunt` | `Wigner_3J.Gaunt` | One Gaunt coefficient |
| `mask_coupling` | `Masked.Mask_Coupling` | Coupling matrix of a mask |
| `bin_matrix` | `Masked.Bin_Matrix` | Bin the coupling matrix |
| `bin_spectrum` | `Masked.Bin_Spectrum` | Bin a spectrum |
| `decouple` | `Masked.Decouple` | Solve for the corrected binned spectrum |
| `decouple_u` | `Masked.Decouple_U` | Solve, with uncertainty |
| `apodised_cap` | `Masked.Apodised_Cap` | Value of a cap mask |
| `apodised_cap_spectrum` | `Masked.Apodised_Cap_Spectrum` | Power spectrum of a cap mask |
| `vector_synthesis` | `Vector.Vector_Synthesis` | Tangent field from gradient and curl parts |
| `gradient_field` | `Vector.Gradient_Field` | Tangent field of a gradient |
| `vector_analysis` | `Vector.Vector_Analysis` | Gradient and curl parts of a tangent field |
| `divergence` | `Vector.Divergence` | Divergence of a tangent field |
| `vertical_curl` | `Vector.Vertical_Curl` | Vertical curl of a tangent field |
| `laplacian` | `Vector.Laplacian` | Laplacian of coefficients |
| `inverse_laplacian` | `Vector.Inverse_Laplacian` | Inverse Laplacian |
| `gaussian_smooth` | `Vector.Gaussian_Smooth` | Gaussian smoothing |
| `laplacian_u` | `Vector.Laplacian_U` | Laplacian with uncertainty |
| `inverse_laplacian_u` | `Vector.Inverse_Laplacian_U` | Inverse Laplacian with uncertainty |
| `gaussian_smooth_u` | `Vector.Gaussian_Smooth_U` | Smoothing with uncertainty |
| `vector_work_len` | `Vector.Vector_Work_Len` | Length of the work array |

Types: `Error` and `Error_Kind`, `Text`, `Ring_Family` and `Rings`, `Grid`, the constants `Max_Degree` and `Version`, and in each generic package `Real_Array`, `Complex_Array`, `Variance_Array`, `G.Complex`, `G.Complex_Variance` and `G.Polar`.

### `Ricemath_Sht.To_Text`

**In plain words:** Makes a `Text` value, a short text with no allocation, from a string.

**Call:** `function To_Text (Item : String) return Text`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Item` | `String` | none | The text | cut to 64 characters (`Max_Text`) |

**Result:** A `Text`. `Image` gives the string back.

**Errors:** None. A longer text is cut.

**Example:**

```ada
Put_Line (Image (To_Text ("hello")));
```

```text
hello
```

**Method:** The text is copied into a fixed record.

### `Ricemath_Sht.Image`

**In plain words:** Gives the string of a `Text` value.

**Call:** `function Image (Item : Text) return String`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Item` | `Text` | none | The text | any |

**Result:** The string, with no padding.

**Errors:** None.

**Example:**

```ada
Put_Line (Image (To_Text ("hello")));
```

```text
hello
```

**Method:** The first `Size` characters of the record.

### `Ricemath_Sht.Invalid_Input_Error`

**In plain words:** Makes an `Error` of kind `Invalid_Input`. The library uses it for a bad argument.

**Call:** `function Invalid_Input_Error (Name, Reason : String) return Error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Name` | `String` | none | The argument | 64 characters at most |
| `Reason` | `String` | none | The cause | 64 characters at most |

**Result:** An `Error` with `Kind = Invalid_Input`.

**Errors:** None.

**Example:**

```ada
Put_Line (Message (Invalid_Input_Error ("nside", "must be positive")));
```

```text
nside: must be positive
```

**Method:** Stores the two texts in the variant record.

### `Ricemath_Sht.Length_Error`

**In plain words:** Makes an `Error` of kind `Length`. The library uses it for an array of the wrong length.

**Call:** `function Length_Error (Name : String; Expected, Found : Natural) return Error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Name` | `String` | none | The argument | 64 characters at most |
| `Expected` | `Natural` | elements | The needed length | any |
| `Found` | `Natural` | elements | The given length | any |

**Result:** An `Error` with `Kind = Length`.

**Errors:** None.

**Example:**

```ada
Put_Line (Message (Length_Error ("alm", 10, 7)));
```

```text
alm: length 7, expected 10
```

**Method:** Stores the name and the two lengths in the variant record.

### `Ricemath_Sht.Overflow_Error`

**In plain words:** Makes an `Error` of kind `Overflow`. The library uses it when a size does not fit in `Natural`.

**Call:** `function Overflow_Error (Function_Name : String) return Error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Function_Name` | `String` | none | The function | 64 characters at most |

**Result:** An `Error` with `Kind = Overflow`.

**Errors:** None.

**Example:**

```ada
Put_Line (Message (Overflow_Error ("spin_scratch_len")));
```

```text
spin_scratch_len: the value does not fit
```

**Method:** Stores the name in the variant record.

### `Ricemath_Sht.Message`

**In plain words:** Gives the text of an error, the same text as the Rust `Display`.

**Call:** `function Message (Item : Error) return String`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Item` | `Error` | none | The error | any |

**Result:** The text. For `Ok` it is an empty text.

**Errors:** None.

**Example:**

```ada
Put_Line (Message (Write_Error));
```

```text
the writer reported an error
```

**Method:** Builds the text from the kind and the fields.

### `Legendre.Column`

**In plain words:** Writes the Legendre functions of one order `M` for the degrees `M`, `M+1`, and so on.

**Call:** `procedure Column (M : Natural; Cosine : Real; Item : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `M` | `Natural` | none | Order | 0 to 16384 |
| `Cosine` | `Real` | none | Cosine of the colatitude | finite, -1 to 1 |
| `Item` | `Real_Array` | none | Result; `Item (Item'First + I)` is degree `M + I` | not empty; top degree at most 16384 |

**Result:** `Item` holds the orthonormal functions with the Condon-Shortley sign.

**Errors:** `Invalid_Input` for `cosine`, `m` or `out` (fix the argument); `Length` for an empty `Item` (give a longer array).

**Example:**

```ada
declare
   Item : L.Real_Array (0 .. 4);
begin
   L.Column (0, 0.0, Item, Status);
   for I in 0 .. 2 loop
      Put ("degree" & Integer'Image (2 * I) & ": ");
      P (Item (2 * I));
      New_Line;
   end loop;
   L.Column (0, 2.0, Item, Status);
   Put_Line (Message (Status));
end;
```

```text
degree 0: 0.2820947918
degree 2: -0.3153915653
degree 4: 0.3173566407
cosine: must be finite and in [-1, 1]
```

**Method:** A stable recurrence in degree, with a separate exponent for the start value.

### `Legendre.Value`

**In plain words:** Gives one Legendre function for a degree.

**Call:** `procedure Value (M : Natural; Degree : Natural; X : Real; Result : out Real; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `M` | `Natural` | none | Order | 0 to `Degree` |
| `Degree` | `Natural` | none | Degree | at most 16384 |
| `X` | `Real` | none | Cosine of the colatitude | finite, -1 to 1 |

**Result:** `Result` is the function value. It is 0 on an error.

**Errors:** `Invalid_Input` for `degree`, `x` or `m` (fix the argument).

**Example:**

```ada
declare
   V : Long_Float;
begin
   L.Value (0, 2, 0.0, V, Status);
   P (V);
   New_Line;
   L.Value (3, 2, 0.0, V, Status);
   Put_Line (Message (Status));
end;
```

```text
-0.3153915653
degree: must not be below m
```

**Method:** The recurrence of `Column`, with no buffer.

### `Quadrature.Gauss_Legendre_Rings`

**In plain words:** Writes the cosines and the weights of the Gauss-Legendre rule. It is exact for polynomials in the cosine through degree 2n - 1.

**Call:** `procedure Gauss_Legendre_Rings (Cosines : in out Real_Array; Weights : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Cosines` | `Real_Array` | none | Result: cosines of the colatitudes, north to south | 1 to 65535 items |
| `Weights` | `Real_Array` | none | Result: weights, their sum is 2 | same length as `Cosines` |

**Result:** The `n` nodes and weights, where `n` is the length of `Cosines`.

**Errors:** `Length` for an empty or too long `Cosines`, or a `Weights` of another length (fix the length).

**Example:**

```ada
declare
   C, W : Q.Real_Array (1 .. 3);
   E    : Q.Real_Array (1 .. 2);
begin
   Q.Gauss_Legendre_Rings (C, W, Status);
   for I in C'Range loop
      P (C (I)); Put (" "); P (W (I)); New_Line;
   end loop;
   Q.Gauss_Legendre_Rings (C, E, Status);
   Put_Line (Message (Status));
end;
```

```text
0.7745966692 0.5555555556
0.0000000000 0.8888888889
-0.7745966692 0.5555555556
weights: length 2, expected 3
```

**Method:** Newton steps on the Legendre polynomial; the weight is 2 / ((1 - x^2) P_n'(x)^2).

### `Rings_Api.Ring_Weights`

**In plain words:** Writes the cosines and the weights of the rings of a sphere grid of one of four families.

**Call:** `procedure Ring_Weights (Ring_Set : Rings; Cosines : in out Real_Array; Weights : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Ring_Set` | `Rings` | none | Family (`Gauss_Legendre`, `Clenshaw_Curtis`, `Fejer`, `Driscoll_Healy`) and count | count 1 to 65535; 2 or more for Clenshaw-Curtis |
| `Cosines` | `Real_Array` | none | Result: cosines, north to south | length equals the count |
| `Weights` | `Real_Array` | none | Result: weights, their sum is 2 | length equals the count |

**Result:** The cosines and the weights of each ring.

**Errors:** `Invalid_Input` for `rings` (change the count); `Length` for `cosines` or `weights` (fix the length).

**Example:**

```ada
declare
   C, W : R.Real_Array (1 .. 4);
begin
   R.Ring_Weights ((Fejer, 4), C, W, Status);
   for I in C'Range loop
      P (C (I)); Put (" "); P (W (I)); New_Line;
   end loop;
   R.Ring_Weights ((Clenshaw_Curtis, 1), C, W, Status);
   Put_Line (Message (Status));
end;
```

```text
0.9238795325 0.2642977396
0.3826834324 0.7357022604
-0.3826834324 0.7357022604
-0.9238795325 0.2642977396
rings: Clenshaw-Curtis needs both poles
```

**Method:** Cosine sums over the ring angles, O (n^2) work; Gauss-Legendre calls `Gauss_Legendre_Rings`.

### `Uncertainty.Polar`

**In plain words:** Gives the amplitude and the phase of a complex value with their standard uncertainties.

**Call:** `procedure Polar (Value : G.Complex; Variance : G.Complex_Variance; Result : out G.Polar; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Value` | `G.Complex` | unit of the value | Real and imaginary part | finite |
| `Variance` | `G.Complex_Variance` | square of the unit | Variance of each part and the covariance | variances not negative, all finite |
| `Result` | `G.Polar` | unit, radians | Amplitude, its uncertainty, phase, its uncertainty | none |

**Result:** The amplitude, the phase in radians (-pi to pi), and the uncertainties. All are zero on an error.

**Errors:** `Invalid_Input` for `value` or `variance` (fix the argument); `value` is also refused when it is zero within its uncertainty.

**Example:**

```ada
declare
   Item : U.G.Polar;
begin
   U.Polar ((3.0, 4.0), (0.01, 0.01, 0.0), Item, Status);
   P (Item.Amplitude); Put (" "); P (Item.Amplitude_Std_Dev); Put (" ");
   P (Item.Phase); Put (" "); P (Item.Phase_Std_Dev); New_Line;
   U.Polar ((0.0, 0.0), (0.01, 0.01, 0.0), Item, Status);
   Put_Line (Message (Status));
end;
```

```text
5.0000000000 0.1000000000 0.9272952180 0.0200000000
value: is zero within its uncertainty
```

**Method:** First derivative of hypot and atan2 along and across the direction of the value.

### `Rotation.Wigner_D`

**In plain words:** Writes the table of the middle factor d of the Wigner D matrix for a degree and an angle.

**Call:** `procedure Wigner_D (L : Natural; Beta : Real; Output : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `L` | `Natural` | none | Degree | at most 1024 |
| `Beta` | `Real` | radians | Angle | finite |
| `Output` | `Real_Array` | none | Result, row order, orders -L to L | length (2 L + 1)^2 |

**Result:** The matrix `d^l_ab (beta)`. Each row has unit norm.

**Errors:** `Invalid_Input` for `l` or `beta`; `Length` for `out` (fix the length).

**Example:**

```ada
declare
   D : W.Real_Array (0 .. 8);
begin
   W.Wigner_D (1, Ada.Numerics.Pi / 2.0, D, Status);
   for Row in 0 .. 2 loop
      for Col in 0 .. 2 loop
         P (D (3 * Row + Col)); Put (" ");
      end loop;
      New_Line;
   end loop;
   W.Wigner_D (1, Ada.Numerics.Pi / 2.0, D (0 .. 3), Status);
   Put_Line (Message (Status));
end;
```

```text
0.5000000000 0.7071067812 0.5000000000 
-0.7071067812 -0.0000000000 0.7071067812 
0.5000000000 -0.7071067812 0.5000000000 
out: length 4, expected 9
```

**Method:** A scaled three-term recurrence from both ends; work is O (l^2).

### `Rotation.Rotate`

**In plain words:** Rotates the coefficients of a real map in place by three Euler angles.

**Call:** `procedure Rotate (Coefficients : in out Complex_Array; Top : Natural; Alpha, Beta, Gamma : Real; Scratch : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Coefficients` | `Complex_Array` | unit of the map | Coefficients by order, then degree | length (Top + 1) (Top + 2) / 2; finite; order 0 real |
| `Top` | `Natural` | none | Top degree | at most 1024 |
| `Alpha`, `Beta`, `Gamma` | `Real` | radians | Euler angles | finite |
| `Scratch` | `Real_Array` | none | Work space | at least (2 Top + 1)^2 + 2 (Top + 1) |

**Result:** `Coefficients` holds the rotated values.

**Errors:** `Invalid_Input` for `top`, `coefficients`, `alpha`, `beta` or `gamma`; `Length` for `coefficients` or `scratch`.

**Example:**

```ada
declare
   A  : W.Complex_Array (0 .. 2) := [(0.0, 0.0), (1.0, 0.0), (0.0, 0.0)];
   Sc : W.Real_Array (0 .. 12);
begin
   W.Rotate (A, 1, 0.0, Ada.Numerics.Pi / 2.0, 0.0, Sc, Status);
   for I in A'Range loop
      P (A (I).Re); Put (" "); P (A (I).Im); New_Line;
   end loop;
end;
```

```text
0.0000000000 0.0000000000
0.0000000000 0.0000000000
-0.7071067812 0.0000000000
```

**Method:** Each degree uses `D = exp (-i a alpha) d_ab exp (-i b gamma)`; work is O (top^3).

### `Rotation.Rotate_U`

**In plain words:** Rotates like `Rotate` and gives the variance of each rotated coefficient.

**Call:** `procedure Rotate_U (Coefficients : in out Complex_Array; Std_Dev : Real_Array; Top : Natural; Alpha, Beta, Gamma : Real; Uncertainty : in out Variance_Array; Scratch : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Coefficients` | `Complex_Array` | unit of the map | As for `Rotate` | as for `Rotate` |
| `Std_Dev` | `Real_Array` | unit of the map | One value, or interleaved real and imaginary values | not negative, finite |
| `Uncertainty` | `Variance_Array` | square of the unit | Result: variance and covariance | one item for each coefficient |
| `Scratch` | `Real_Array` | none | Work space | as for `Rotate` |

**Result:** The rotated coefficients and their variances.

**Errors:** Those of `Rotate`; `Invalid_Input` for `std_dev`; `Length` for `std_dev` or `uncertainty`.

**Example:**

```ada
declare
   A  : W.Complex_Array (0 .. 2) := [(0.0, 0.0), (1.0, 0.0), (0.0, 0.0)];
   Sd : constant W.Real_Array (0 .. 0) := [0 => 0.1];
   Un : W.Variance_Array (0 .. 2);
   Sc : W.Real_Array (0 .. 12);
begin
   W.Rotate_U (A, Sd, 1, 0.0, Ada.Numerics.Pi / 2.0, 0.0, Un, Sc, Status);
   for I in A'Range loop
      P (A (I).Re); Put (" "); P (Un (I).Re); Put (" ");
      P (Un (I).Im); New_Line;
   end loop;
   W.Rotate_U (A, Sd (0 .. -1), 1, 0.0, 0.0, 0.0, Un, Sc, Status);
   Put_Line (Message (Status));
end;
```

```text
0.0000000000 0.0100000000 0.0000000000
0.0000000000 0.0200000000 0.0000000000
-0.7071067812 0.0050000000 0.0100000000
std_dev: length 0, expected 6
```

**Method:** The rotation is linear, so each variance is the sum of the squared weights times the input variances.

### `Rotation.Power_Spectrum`

**In plain words:** Gives the mean squared coefficient of each degree.

**Call:** `procedure Power_Spectrum (Coefficients : Complex_Array; Top : Natural; Output : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Coefficients` | `Complex_Array` | unit of the map | Coefficients by order, then degree | length (Top + 1) (Top + 2) / 2; finite; order 0 real |
| `Top` | `Natural` | none | Top degree | at most 16384 |
| `Output` | `Real_Array` | square of the unit | Result: one value for each degree | length Top + 1 |

**Result:** `C_l = (|a_l0|^2 + 2 sum over m > 0 of |a_lm|^2) / (2 l + 1)`.

**Errors:** `Invalid_Input` for `top` or `coefficients`; `Length` for `coefficients` or `out`.

**Example:**

```ada
declare
   A  : constant W.Complex_Array (0 .. 2) :=
     [(1.0, 0.0), (1.0, 0.0), (0.0, 1.0)];
   Pw : W.Real_Array (0 .. 1);
begin
   W.Power_Spectrum (A, 1, Pw, Status);
   for I in Pw'Range loop
      P (Pw (I)); New_Line;
   end loop;
   W.Power_Spectrum (A, 1, Pw (0 .. 0), Status);
   Put_Line (Message (Status));
end;
```

```text
1.0000000000
1.0000000000
out: length 1, expected 2
```

**Method:** A direct sum over the orders of each degree.

### `Rotation.Power_Spectrum_U`

**In plain words:** Gives the power of each degree, its standard uncertainty and the noise bias.

**Call:** `procedure Power_Spectrum_U (Coefficients : Complex_Array; Std_Dev : Real_Array; Top : Natural; Output, Uncertainty, Noise_Bias : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Coefficients` | `Complex_Array` | unit of the map | As for `Power_Spectrum` | as for `Power_Spectrum` |
| `Std_Dev` | `Real_Array` | unit of the map | One value, or interleaved values | not negative, finite |
| `Output`, `Uncertainty`, `Noise_Bias` | `Real_Array` | square of the unit | Results | length Top + 1 |

**Result:** The power, its uncertainty by the first derivative, and the exact bias for zero-mean noise.

**Errors:** Those of `Power_Spectrum`; `Invalid_Input` for `std_dev`; `Length` for `uncertainty` or `noise_bias`.

**Example:**

```ada
declare
   A  : constant W.Complex_Array (0 .. 2) :=
     [(1.0, 0.0), (1.0, 0.0), (0.0, 1.0)];
   Sd : constant W.Real_Array (0 .. 0) := [0 => 0.1];
   Pw, Pu, Nb : W.Real_Array (0 .. 1);
begin
   W.Power_Spectrum_U (A, Sd, 1, Pw, Pu, Nb, Status);
   for I in Pw'Range loop
      P (Pw (I)); Put (" "); P (Pu (I)); Put (" "); P (Nb (I)); New_Line;
   end loop;
   W.Power_Spectrum_U (A, Sd, 1, Pw, Pu, Nb (0 .. 0), Status);
   Put_Line (Message (Status));
end;
```

```text
1.0000000000 0.2000000000 0.0100000000
1.0000000000 0.1490711985 0.0166666667
noise_bias: length 1, expected 2
```

**Method:** First-derivative propagation of the input variances.

### `Spin.Spin_Column`

**In plain words:** Writes the spin-weighted harmonics of one order for the degrees from `max (|M|, |Spin|)`.

**Call:** `procedure Spin_Column (Spin : Integer; M : Integer; Theta : Real; Output : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Spin` | `Integer` | none | Spin weight | `abs` at most 4096 |
| `M` | `Integer` | none | Order | `abs` at most 4096 |
| `Theta` | `Real` | radians | Colatitude | finite |
| `Output` | `Real_Array` | none | Result; first item is degree `max (|M|, |Spin|)` | not empty; top degree at most 4096 |

**Result:** The values of the functions without the factor `e^(i m phi)`.

**Errors:** `Invalid_Input` for `spin`, `m`, `theta` or `out`; `Length` for an empty `Output`.

**Example:**

```ada
declare
   O : S.Real_Array (0 .. 2);
begin
   S.Spin_Column (2, 2, 1.0, O, Status);
   for I in O'Range loop
      P (O (I)); New_Line;
   end loop;
end;
```

```text
0.0333245834
0.1427730075
0.3051700836
```

**Method:** `(-1)^s sqrt ((2 l + 1) / (4 pi)) d^l_(m,-s) (theta)` by the recurrence of the Wigner d function.

### `Spin.Spin_Value`

**In plain words:** Gives one spin-weighted harmonic of a degree.

**Call:** `procedure Spin_Value (Spin : Integer; M : Integer; Degree : Natural; Theta : Real; Value : out Real; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Spin` | `Integer` | none | Spin weight | `abs` at most 4096 |
| `M` | `Integer` | none | Order | `abs` at most 4096 |
| `Degree` | `Natural` | none | Degree | from `max (|M|, |Spin|)` to 4096 |
| `Theta` | `Real` | radians | Colatitude | finite |

**Result:** `Value` is the function value without `e^(i m phi)`.

**Errors:** `Invalid_Input` for `spin`, `m`, `theta` or `degree`.

**Example:**

```ada
declare
   V : Long_Float;
begin
   S.Spin_Value (2, 2, 3, 1.0, V, Status);
   P (V); New_Line;
   S.Spin_Value (2, 2, 1, 1.0, V, Status);
   Put_Line (Message (Status));
end;
```

```text
0.1427730075
degree: must be from max(|m|, |spin|) to 4096
```

**Method:** The recurrence of `Spin_Column`.

### `Spin.Equal_Area_Rings`

**In plain words:** Writes the rings of the equal-area grid: cosine, pixel count and first longitude for each ring.

**Call:** `procedure Equal_Area_Rings (N_Side : Natural; Output : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `N_Side` | `Natural` | none | Grid size | 1 to 4096 |
| `Output` | `Real_Array` | none, none, radians | Result: 3 values for each of the 4 N_Side - 1 rings | length 3 (4 N_Side - 1) |

**Result:** For each ring, from the north: the cosine of the colatitude, the number of pixels and the first longitude.

**Errors:** `Invalid_Input` for `n_side`; `Length` for `out`.

**Example:**

```ada
declare
   O : S.Real_Array (0 .. 8);
begin
   S.Equal_Area_Rings (1, O, Status);
   for I in 0 .. 2 loop
      P (O (3 * I)); Put (" "); P (O (3 * I + 1)); Put (" ");
      P (O (3 * I + 2)); New_Line;
   end loop;
   S.Equal_Area_Rings (0, O, Status);
   Put_Line (Message (Status));
end;
```

```text
0.6666666667 4.0000000000 0.7853981634
0.0000000000 4.0000000000 0.0000000000
-0.6666666667 4.0000000000 0.7853981634
n_side: must be from 1 to 4096
```

**Method:** A closed formula for the ring of the polar caps and the belt.

### `Spin.Spin_Scratch_Len`

**In plain words:** Gives the length of the work array that the spin transforms need.

**Call:** `function Spin_Scratch_Len (Top : Natural) return Natural`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Top` | `Natural` | none | Top degree | any |

**Result:** `5 * Top + 3`, cut to `Natural'Last`.

**Errors:** None.

**Example:**

```ada
Put_Line (Natural'Image (S.Spin_Scratch_Len (2)));
```

```text
 13
```

**Method:** A product and a sum with a cut at the largest `Natural`.

### `Spin.Equal_Area_Pixels`

**In plain words:** Gives the number of pixels of the equal-area grid.

**Call:** `procedure Equal_Area_Pixels (N_Side : Natural; Pixels : out Natural; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `N_Side` | `Natural` | none | Grid size | 1 to 4096 |

**Result:** `Pixels` is `12 N_Side^2`.

**Errors:** `Invalid_Input` for `n_side` (use 1 to 4096).

**Example:**

```ada
declare
   Count : Natural;
begin
   S.Equal_Area_Pixels (2, Count, Status);
   Put_Line (Natural'Image (Count));
   S.Equal_Area_Pixels (0, Count, Status);
   Put_Line (Message (Status));
end;
```

```text
 48
n_side: must be from 1 to 4096
```

**Method:** A product.

### `Spin.Spin_Coefficient_Index`

**In plain words:** Gives the place of the coefficient of degree `L` and order `M` in the coefficients of a complex field.

**Call:** `procedure Spin_Coefficient_Index (Top : Natural; L : Natural; M : Integer; Index : out Natural; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Top` | `Natural` | none | Top degree | at most 4096 |
| `L` | `Natural` | none | Degree | at most `Top` |
| `M` | `Integer` | none | Order | `abs M` at most `L` |

**Result:** `Index`, counted from 0, in an array of length (Top + 1)^2.

**Errors:** `Invalid_Input` for `top`, `l` or `m`.

**Example:**

```ada
declare
   Place : Natural;
begin
   S.Spin_Coefficient_Index (2, 1, -1, Place, Status);
   Put_Line (Natural'Image (Place));
   S.Spin_Coefficient_Index (2, 3, 0, Place, Status);
   Put_Line (Message (Status));
end;
```

```text
 1
l: must not exceed top
```

**Method:** `L^2 + L + M`.

### `Spin.Spin_Synthesis`

**In plain words:** Builds the map of a spin field from its coefficients on the equal-area grid.

**Call:** `procedure Spin_Synthesis (Spin : Integer; Coefficients : Complex_Array; Top : Natural; N_Side : Natural; Map : in out Complex_Array; Scratch : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Spin` | `Integer` | none | Spin weight | `abs` at most 4096 |
| `Coefficients` | `Complex_Array` | unit of the field | Coefficients, orders -Top to Top | length (Top + 1)^2; finite |
| `Top` | `Natural` | none | Top degree | at most 4096 |
| `N_Side` | `Natural` | none | Grid size | 1 to 4096 |
| `Map` | `Complex_Array` | unit of the field | Result, pixels from the north | length 12 N_Side^2 |
| `Scratch` | `Real_Array` | none | Work space | at least `Spin_Scratch_Len (Top)` |

**Result:** Each pixel is the sum over l and m of `a_lm sY_lm`.

**Errors:** `Invalid_Input` for `spin`, `n_side`, `top` or `coefficients`; `Length` for `coefficients`, `map` or `scratch`.

**Example:**

```ada
declare
   Co  : constant S.Complex_Array (0 .. 3) :=
     [(1.0, 0.0), (0.0, 0.0), (0.5, 0.0), (0.0, 0.0)];
   Map : S.Complex_Array (0 .. 11);
   Sc  : S.Real_Array (0 .. 7);
begin
   S.Spin_Synthesis (0, Co, 1, 1, Map, Sc, Status);
   for I in 0 .. 3 loop
      P (Map (I).Re); Put (" "); P (Map (I).Im); New_Line;
   end loop;
   S.Spin_Synthesis (0, Co, 1, 0, Map, Sc, Status);
   Put_Line (Message (Status));
end;
```

```text
0.3449589091 -0.1820914051
-0.0192239011 -0.1820914051
-0.0192239011 0.1820914051
0.3449589091 0.1820914051
n_side: must be from 1 to 4096
```

**Method:** Sums by ring with the recurrence of `Spin_Column`.

### `Spin.Spin_Analysis`

**In plain words:** Finds the coefficients of a spin field from a map on the equal-area grid.

**Call:** `procedure Spin_Analysis (Spin : Integer; Map : Complex_Array; N_Side : Natural; Top : Natural; Coefficients : in out Complex_Array; Scratch : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Spin` | `Integer` | none | Spin weight | `abs` at most 4096 |
| `Map` | `Complex_Array` | unit of the field | Pixels from the north | length 12 N_Side^2; finite |
| `N_Side` | `Natural` | none | Grid size | 1 to 4096 |
| `Top` | `Natural` | none | Top degree | at most 4096 |
| `Coefficients` | `Complex_Array` | unit of the field | Result | length (Top + 1)^2 |
| `Scratch` | `Real_Array` | none | Work space | at least `Spin_Scratch_Len (Top)` |

**Result:** `a_lm = w sum of f conj (sY_lm)` with `w = 4 pi / (12 N_Side^2)`. The sum is not an exact quadrature, so the result is near the input and not equal to it.

**Errors:** `Invalid_Input` for `spin`, `n_side`, `top` or `map`; `Length` for `map`, `coefficients` or `scratch`.

**Example:**

```ada
declare
   Co  : constant S.Complex_Array (0 .. 3) :=
     [(1.0, 0.0), (0.0, 0.0), (0.5, 0.0), (0.0, 0.0)];
   Map : S.Complex_Array (0 .. 11);
   Sc  : S.Real_Array (0 .. 7);
   Back : S.Complex_Array (0 .. 3);
begin
   S.Spin_Synthesis (0, Co, 1, 1, Map, Sc, Status);
   S.Spin_Analysis (0, Map, 1, 1, Back, Sc, Status);
   for I in 0 .. 3 loop
      P (Back (I).Re); Put (" "); P (Back (I).Im); New_Line;
   end loop;
   S.Spin_Analysis (0, Map (0 .. 5), 1, 1, Back, Sc, Status);
   Put_Line (Message (Status));
end;
```

```text
1.0555555556 -0.0000000000
0.0000000000 0.0000000000
0.4444444444 -0.0000000000
-0.0000000000 -0.0000000000
map: length 6, expected 12
```

**Method:** An equal-weight sum over the pixels.

### `Spin.Spin_Analysis_Refined`

**In plain words:** Repeats the analysis on the rest of the map to reduce the error of the equal-weight sum.

**Call:** `procedure Spin_Analysis_Refined (Spin : Integer; Map : Complex_Array; N_Side : Natural; Top : Natural; Iterations : Natural; Coefficients, Residual, Delta_Buffer : in out Complex_Array; Scratch : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Spin`, `Map`, `N_Side`, `Top` | as for `Spin_Analysis` | as for `Spin_Analysis` | as for `Spin_Analysis` | as for `Spin_Analysis` |
| `Iterations` | `Natural` | none | Number of refinement steps | any |
| `Coefficients` | `Complex_Array` | unit of the field | Result | length (Top + 1)^2 |
| `Residual` | `Complex_Array` | unit of the field | Work space | length of the map |
| `Delta_Buffer` | `Complex_Array` | unit of the field | Work space | length of the coefficients |
| `Scratch` | `Real_Array` | none | Work space | at least `Spin_Scratch_Len (Top)` |

**Result:** The refined coefficients.

**Errors:** Those of `Spin_Analysis`; `Length` for `residual` or `delta`.

**Example:**

```ada
declare
   Co  : constant S.Complex_Array (0 .. 3) :=
     [(1.0, 0.0), (0.0, 0.0), (0.5, 0.0), (0.0, 0.0)];
   Map : S.Complex_Array (0 .. 11);
   Sc  : S.Real_Array (0 .. 7);
   Back : S.Complex_Array (0 .. 3);
begin
   S.Spin_Synthesis (0, Co, 1, 1, Map, Sc, Status);
   declare
      Res : S.Complex_Array (0 .. 11);
      Dl  : S.Complex_Array (0 .. 3);
   begin
      S.Spin_Analysis_Refined (0, Map, 1, 1, 3, Back, Res, Dl, Sc, Status);
      for I in 0 .. 3 loop
         P (Back (I).Re); Put (" "); P (Back (I).Im); New_Line;
      end loop;
      S.Spin_Analysis_Refined
        (0, Map, 1, 1, 3, Back, Res (0 .. 2), Dl, Sc, Status);
      Put_Line (Message (Status));
   end;
end;
```

```text
0.9999904740 -0.0000000000
0.0000000000 0.0000000000
0.4999237921 0.0000000000
-0.0000000000 0.0000000000
residual: length 3, expected 12
```

**Method:** Analysis, synthesis of the result, and analysis of the difference, repeated `Iterations` times.

### `Spin.Spin_Synthesis_U`

**In plain words:** Builds the map like `Spin_Synthesis` and gives the variance of each pixel.

**Call:** `procedure Spin_Synthesis_U (Spin : Integer; Coefficients : Complex_Array; Std_Dev : Real_Array; Top : Natural; N_Side : Natural; Map : in out Complex_Array; Variance : in out Variance_Array; Scratch : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Spin`, `Coefficients`, `Top`, `N_Side`, `Map`, `Scratch` | as for `Spin_Synthesis` | as for `Spin_Synthesis` | as for `Spin_Synthesis` | as for `Spin_Synthesis` |
| `Std_Dev` | `Real_Array` | unit of the field | One value, or interleaved real and imaginary values of each coefficient | not negative, finite; 1 or 2 (Top + 1)^2 items |
| `Variance` | `Variance_Array` | square of the unit | Result: variance and covariance of each pixel | length 12 N_Side^2 |

**Result:** The map and the exact variances.

**Errors:** Those of `Spin_Synthesis`; `Invalid_Input` for `std_dev`; `Length` for `std_dev` or `variance`.

**Example:**

```ada
declare
   Co  : constant S.Complex_Array (0 .. 3) :=
     [(1.0, 0.0), (0.0, 0.0), (0.5, 0.0), (0.0, 0.0)];
   Map : S.Complex_Array (0 .. 11);
   Sc  : S.Real_Array (0 .. 7);
   Sd  : constant S.Real_Array (0 .. 0) := [0 => 0.1];
   Var : S.Variance_Array (0 .. 11);
begin
   S.Spin_Synthesis_U (0, Co, Sd, 1, 1, Map, Var, Sc, Status);
   for I in 0 .. 1 loop
      P (Map (I).Re); Put (" "); P (Var (I).Re); Put (" ");
      P (Var (I).Im); New_Line;
   end loop;
   S.Spin_Synthesis_U (0, Co, [0 => -0.1], 1, 1, Map, Var, Sc, Status);
   Put_Line (Message (Status));
end;
```

```text
0.3449589091 0.0031830989 0.0031830989
-0.0192239011 0.0031830989 0.0031830989
std_dev: must be finite and nonnegative
```

**Method:** The synthesis is linear, so each variance is a sum of squared weights times the input variances.

### `Spin.Spin_Analysis_U`

**In plain words:** Finds the coefficients like `Spin_Analysis` and gives the variance of each coefficient.

**Call:** `procedure Spin_Analysis_U (Spin : Integer; Map : Complex_Array; Std_Dev : Real_Array; N_Side : Natural; Top : Natural; Coefficients : in out Complex_Array; Variance : in out Variance_Array; Scratch : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Spin`, `Map`, `N_Side`, `Top`, `Coefficients`, `Scratch` | as for `Spin_Analysis` | as for `Spin_Analysis` | as for `Spin_Analysis` | as for `Spin_Analysis` |
| `Std_Dev` | `Real_Array` | unit of the field | One value, or interleaved real and imaginary values of each pixel | not negative, finite; 1 or 2 * 12 N_Side^2 items |
| `Variance` | `Variance_Array` | square of the unit | Result: variance and covariance of each coefficient | length (Top + 1)^2 |

**Result:** The coefficients and the exact variances.

**Errors:** Those of `Spin_Analysis`; `Invalid_Input` for `std_dev`; `Length` for `std_dev` or `variance`.

**Example:**

```ada
declare
   Co  : constant S.Complex_Array (0 .. 3) :=
     [(1.0, 0.0), (0.0, 0.0), (0.5, 0.0), (0.0, 0.0)];
   Map : S.Complex_Array (0 .. 11);
   Sc  : S.Real_Array (0 .. 7);
   Back : S.Complex_Array (0 .. 3);
begin
   S.Spin_Synthesis (0, Co, 1, 1, Map, Sc, Status);
   declare
      Sd   : constant S.Real_Array (0 .. 0) := [0 => 0.1];
      Varc : S.Variance_Array (0 .. 3);
   begin
      S.Spin_Analysis_U (0, Map, Sd, 1, 1, Back, Varc, Sc, Status);
      for I in 0 .. 1 loop
         P (Back (I).Re); Put (" "); P (Varc (I).Re); Put (" ");
         P (Varc (I).Im); New_Line;
      end loop;
      S.Spin_Analysis_U (0, Map, [0 => -0.1], 1, 1, Back, Varc, Sc, Status);
      Put_Line (Message (Status));
   end;
end;
```

```text
1.0555555556 0.0110537519 0.0110537519
0.0000000000 0.0104719755 0.0104719755
std_dev: must be finite and nonnegative
```

**Method:** The analysis is linear, so each variance is a sum of squared weights times the input variances.

The five procedures of `Wigner_3J` take whole-number degrees (`Natural`) and orders (`Integer`), with no unit. The instance is `package X is new Ricemath_Sht.Wigner_3J (Long_Float);`. The examples below call it `X`, use `V : Long_Float`, `J3, Count : Natural` and `Status : Error`. A forbidden combination (orders that do not sum to 0, the triangle rule, an odd sum with all orders 0) gives 0, not an error. The computation runs in `Long_Float` for both types. The functions have no `_U` forms because all inputs are whole numbers. Method: three-term recurrence in the third degree, with the sum rule for the size.

### `Wigner_3J.Wigner_3J`

**In plain words:** Gives the Wigner 3j symbol of three angular momenta.

**Call:** `procedure Wigner_3J (J1, J2, J3 : Natural; M1, M2, M3 : Integer; Value : out Real; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `J1`, `J2`, `J3` | `Natural` | none | Degrees | J1, J2 at most 1023; J3 at most 2046 |
| `M1`, `M2`, `M3` | `Integer` | none | Orders | abs M at most the degree of its column |

**Result:** The symbol (j1 j2 j3; m1 m2 m3).

**Errors:** `Invalid_Input` for `j1`, `j2`, `j3`, `m1`, `m2` or `m3` (use a smaller degree, or an order inside the degree).

**Example:**

```ada
X.Wigner_3J (1, 1, 0, 0, 0, 0, V, Status);
P (V); New_Line;
```

```text
-0.5773502692
```

### `Wigner_3J.Wigner_3J_Range`

**In plain words:** Gives the first j3 and the number of j3 values of a family with j1, j2, m1 and m2 fixed.

**Call:** `procedure Wigner_3J_Range (J1, J2 : Natural; M1, M2 : Integer; J3_Min : out Natural; Count : out Natural; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `J1`, `J2` | `Natural` | none | Degrees | at most 1023 |
| `M1`, `M2` | `Integer` | none | Orders | abs M at most its degree |

**Result:** `J3_Min` and `Count`.

**Errors:** `Invalid_Input` for `j1`, `j2`, `m1` or `m2`.

**Example:**

```ada
X.Wigner_3J_Range (1, 1, 0, 0, J3, Count, Status);
Put_Line (Natural'Image (J3) & Natural'Image (Count));
```

```text
 0 3
```

### `Wigner_3J.Wigner_3J_All`

**In plain words:** Fills an array with every symbol of a family, for j3 from J3_Min up.

**Call:** `procedure Wigner_3J_All (J1, J2 : Natural; M1, M2 : Integer; Items : in out Real_Array; J3_Min : out Natural; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `J1`, `J2` | `Natural` | none | Degrees | at most 1023 |
| `M1`, `M2` | `Integer` | none | Orders | abs M at most its degree |
| `Items` | `Real_Array` | none | Result, one item for each j3 | length equals `Count` of `Wigner_3J_Range` |

**Result:** Item i is (j1 j2 j3; m1 m2 -m1-m2) for j3 = J3_Min + i.

**Errors:** `Invalid_Input` as `Wigner_3J_Range`; `Length` for `out` (fix the length). `Items` is unchanged on an error.

**Example:**

```ada
declare
   A : X.Real_Array (0 .. 2);
begin
   X.Wigner_3J_All (1, 1, 0, 0, A, J3, Status);
   for Item of A loop
      P (Item); Put (" ");
   end loop;
   New_Line;
   X.Wigner_3J_All (1, 1, 0, 0, A (0 .. 1), J3, Status);
   Put_Line (Message (Status));
end;
```

```text
-0.5773502692 0.0000000000 0.3651483717 
out: length 2, expected 3
```

### `Wigner_3J.Clebsch_Gordan`

**In plain words:** Gives the Clebsch-Gordan coefficient of two angular momenta.

**Call:** `procedure Clebsch_Gordan (J1 : Natural; M1 : Integer; J2 : Natural; M2 : Integer; J : Natural; M : Integer; Value : out Real; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `J1`, `J2`, `J` | `Natural` | none | Degrees | J1, J2 at most 1023; J at most 2046 |
| `M1`, `M2`, `M` | `Integer` | none | Orders | abs M at most its degree |

**Result:** `(-1)^(j1-j2+m) sqrt(2j+1) (j1 j2 j; m1 m2 -m)`.

**Errors:** `Invalid_Input` for `j1`, `j2`, `j`, `m1`, `m2` or `m`.

**Example:**

```ada
X.Clebsch_Gordan (1, 0, 1, 0, 2, 0, V, Status);
P (V); New_Line;
```

```text
0.8164965809
```

### `Wigner_3J.Gaunt`

**In plain words:** Gives the integral of the product of three spherical harmonics over the sphere.

**Call:** `procedure Gaunt (L1, L2, L3 : Natural; M1, M2, M3 : Integer; Value : out Real; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `L1`, `L2`, `L3` | `Natural` | none | Degrees | L1, L2 at most 1023; L3 at most 2046 |
| `M1`, `M2`, `M3` | `Integer` | none | Orders | abs M at most its degree |

**Result:** The integral of Y1 Y2 Y3 (no conjugate). An odd l1 + l2 + l3 gives 0.

**Errors:** `Invalid_Input` for `l1`, `l2`, `l3`, `m1`, `m2` or `m3`.

**Example:**

```ada
X.Gaunt (1, 1, 2, 0, 0, 0, V, Status);
P (V); New_Line;
```

```text
0.2523132522
```

The seven procedures of `Masked` give the power spectrum of a scalar field on a cut sky. The instance is `package K is new Ricemath_Sht.Masked (Long_Float);`. The examples below call it `K`, use `Status : Error`, `V : Long_Float` and arrays of type `K.Real_Array`. Arrays are read from their first index. The spectrum `W` of a mask is without unit when the mask is a number between 0 and 1: `W (l) = (|a_l0|^2 + 2 sum |a_lm|^2) / (2 l + 1)`. A mask equal to 1 gives `W (0) = 4 pi` and the unit coupling matrix. `K.Work_Array` is an array of `Long_Float` that the call uses as work space. The computation runs in `Long_Float` for both types. Method: sum over the 3j family of `Wigner_3J`, then Gauss-Jordan elimination with partial pivoting.

### `Masked.Mask_Coupling`

**In plain words:** Gives the coupling matrix of a mask for the degrees 0 to Top.

**Call:** `procedure Mask_Coupling (W : Real_Array; Top : Natural; Items : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `W` | `Real_Array` | none | Power spectrum of the mask; a degree beyond its length counts as 0 | not empty, finite, not negative |
| `Top` | `Natural` | none | Largest degree | at most 1023 |

**Result:** `Items` holds (Top + 1)^2 values, row by row. The matrix has no unit.

**Errors:** `Invalid_Input` for `top` or `w`; `Length` for `out` (give (Top + 1)^2 items).

**Example:**

```ada
K.Mask_Coupling ([4.0 * Ada.Numerics.Pi, 0.0, 0.0], 1, M, Status);
P (M (0)); P (M (1)); New_Line;
```

```text
1.0000000000 0.0000000000
```

### `Masked.Bin_Matrix`

**In plain words:** Averages the coupling matrix over pairs of bins.

**Call:** `procedure Bin_Matrix (M : Real_Array; Top : Natural; Edges : Edge_Array; Items : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `M` | `Real_Array` | none | Coupling matrix, (Top + 1)^2 values | exact length |
| `Top` | `Natural` | none | Largest degree | at most 1023 |
| `Edges` | `Edge_Array` | none | Bin edges; bin b holds the degrees Edges (b) to Edges (b + 1) - 1 | 2 or more, rising, last at most Top + 1 |

**Result:** `Items` holds bins^2 values.

**Errors:** `Invalid_Input` for `top` or `edges`; `Length` for `m` or `out`.

**Example:**

```ada
-- M holds the values 0.0 to 15.0.
K.Bin_Matrix (M, 3, [0, 4], One, Status);
P (One (0)); New_Line;
```

```text
30.0000000000
```

### `Masked.Bin_Spectrum`

**In plain words:** Averages a spectrum over bins.

**Call:** `procedure Bin_Spectrum (C : Real_Array; Edges : Edge_Array; Items : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `C` | `Real_Array` | any | Spectrum | any |
| `Edges` | `Edge_Array` | none | Bin edges | 2 or more, rising, last at most `C'Length` |

**Result:** `Items` holds one mean for each bin.

**Errors:** `Invalid_Input` for `edges`; `Length` for `out`.

**Example:**

```ada
K.Bin_Spectrum ([1.0, 2.0, 3.0, 6.0], [0, 2, 4], Two, Status);
P (Two (0)); P (Two (1)); New_Line;
```

```text
1.5000000000 4.5000000000
```

### `Masked.Decouple`

**In plain words:** Solves the binned coupling matrix for the corrected binned spectrum.

**Call:** `procedure Decouple (K : Real_Array; N : Natural; C : Real_Array; Work : in out Work_Array; Items : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `K` | `Real_Array` | none | Binned coupling matrix, N x N, row by row | finite |
| `N` | `Natural` | none | Number of bins | at least 1 |
| `C` | `Real_Array` | any | Measured binned spectrum | N items |
| `Work` | `Work_Array` | none | Work space | `Decouple_Work_Len (N)` items |

**Result:** `Items` holds the corrected spectrum, N items.

**Errors:** `Invalid_Input` for `n` or `k` (a matrix that cannot be solved: use wider bins); `Length` for `k`, `c`, `work` or `out`.

**Example:**

```ada
K.Decouple ([2.0, 0.0, 0.0, 4.0], 2, [2.0, 8.0], Work, Two, Status);
P (Two (0)); P (Two (1)); New_Line;
```

```text
1.0000000000 2.0000000000
```

### `Masked.Decouple_U`

**In plain words:** Solves like `Decouple` and gives the uncertainty of each result.

**Call:** `procedure Decouple_U (K : Real_Array; N : Natural; C, Std_Dev : Real_Array; Work : in out Work_Array; Items, Uncertainty : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Std_Dev` | `Real_Array` | as `C` | Standard deviation of each item of `C` | N items, finite, not negative |
| other | | | as `Decouple` | |

**Result:** `Items` as `Decouple`; `Uncertainty` holds N standard deviations.

**Errors:** As `Decouple`; `Invalid_Input` for `std_dev`; `Length` for `std_dev` or `uncertainty`.

**Example:**

```ada
K.Decouple_U ([2.0, 0.0, 0.0, 4.0], 2, [2.0, 8.0], [1.0, 2.0], Work, Two, U, Status);
P (U (0)); P (U (1)); New_Line;
```

```text
0.5000000000 0.5000000000
```

### `Masked.Apodised_Cap`

**In plain words:** Gives the value of a cap mask at a colatitude: 1 inside, 0 outside, a smooth edge of the given width.

**Call:** `procedure Apodised_Cap (Theta, Radius, Width : Real; Result : out Real; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Theta` | `Real` | radian | Colatitude | 0 to pi |
| `Radius` | `Real` | radian | Cap radius | above 0, at most pi |
| `Width` | `Real` | radian | Width of the edge | 0 to `Radius` |

**Result:** `Result`, a number from 0 to 1 (0 on an error).

**Errors:** `Invalid_Input` for `theta`, `radius` or `width`.

**Example:**

```ada
K.Apodised_Cap (0.75, 1.0, 0.5, V, Status);
P (V); New_Line;
```

```text
0.5000000000
```

### `Masked.Apodised_Cap_Spectrum`

**In plain words:** Gives the power spectrum W of a cap mask for the degrees 0 to Top.

**Call:** `procedure Apodised_Cap_Spectrum (Radius, Width : Real; Top : Natural; Work : Work_Array; Items : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Radius`, `Width` | `Real` | radian | As `Apodised_Cap` | as `Apodised_Cap` |
| `Top` | `Natural` | none | Largest degree | at most 2046 |
| `Work` | `Work_Array` | none | Not used for storage; its length is checked | `Apodised_Cap_Work_Len (Top)` items |

**Result:** `Items` holds W for the degrees 0 to Top. Pass it to `Mask_Coupling`.

**Errors:** `Invalid_Input` for `top`, `radius` or `width`; `Length` for `out` or `work`.

**Example:**

```ada
K.Apodised_Cap_Spectrum (1.0, 0.5, 2047, Work, Items, Status);
Put_Line (Message (Status));
```

```text
top: must be at most 2046
```

The procedures of `Vector` work on a sphere and a tangent field with a north and an east part. The instance is `package X is new Ricemath_Sht.Vector (Long_Float);`. The examples below call it `X`, use `Status : Error`, and set `A` to the coefficients of a scalar field with `Top = 1`: `A (1)` is degree 1, order 0, and it is 1.0. The scalar coefficients have order m from 0 to l and `(Top + 1) (Top + 2) / 2` items; order 0 has no imaginary part. The gradient part S and the curl part T are potentials: `v = grad S + r x grad T`. Degree 0 has no vector part and is written as zero. `X.Sp` is the instance of `Spin` that the package uses. The computation runs in `Long_Float` for both types. Method: Laplace-Beltrami calculus on the sphere and the spin-1 transform of `Spin`.

### `Vector.Vector_Work_Len`

**In plain words:** Gives the length of the `Work` array.

**Call:** `function Vector_Work_Len (Top, N_Side : Natural) return Natural`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Top`, `N_Side` | `Natural` | none | Degree and grid size | none |

**Result:** `2 (12 N_Side^2 + (Top + 1)^2)`.

**Errors:** None.

**Example:**

```ada
Put_Line (Natural'Image (X.Vector_Work_Len (1, 2)));
```

```text
 104
```

### `Vector.Vector_Synthesis`

**In plain words:** Builds the north and east map of a tangent field from its gradient and curl coefficients.

**Call:** `procedure Vector_Synthesis (Gradient, Curl : Complex_Array; Top : Natural; Radius : Real; N_Side : Natural; North, East : in out Real_Array; Work : in out Complex_Array; Scratch : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Gradient`, `Curl` | `Complex_Array` | field unit times length | Coefficients of S and T | finite; length (Top + 1)(Top + 2)/2 |
| `Top` | `Natural` | none | Top degree | at most 4096 |
| `Radius` | `Real` | length | Radius of the sphere | finite, above 0 |
| `N_Side` | `Natural` | none | Grid size | 1 to 4096 |
| `Work` | `Complex_Array` | none | Work space | at least `Vector_Work_Len (Top, N_Side)` |
| `Scratch` | `Real_Array` | none | Work space | at least `Spin_Scratch_Len (Top)` |
| `North`, `East` | `Real_Array` | unit of S divided by length | Result | length 12 N_Side^2 |

**Result:** The maps `North` and `East`.

**Errors:** `Invalid_Input` for `top`, `n_side`, `radius`, `gradient` or `curl`; `Length` for `gradient`, `curl`, `north`, `east`, `work` or `scratch`.

**Example:**

```ada
X.Vector_Synthesis (A, Zero, 1, 0.0, 2, North, East, Work, Scr, Status);
Put_Line (Message (Status));
```

```text
radius: must be finite and positive
```

### `Vector.Gradient_Field`

**In plain words:** Builds the north and east map of the gradient of a scalar field.

**Call:** `procedure Gradient_Field (Coefficients : Complex_Array; Top : Natural; Radius : Real; N_Side : Natural; North, East : in out Real_Array; Work : in out Complex_Array; Scratch : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Coefficients` | `Complex_Array` | unit of the field | Coefficients of S | finite; length (Top + 1)(Top + 2)/2 |
| `Top` | `Natural` | none | Top degree | at most 4096 |
| `Radius` | `Real` | length | Radius of the sphere | finite, above 0 |
| `N_Side` | `Natural` | none | Grid size | 1 to 4096 |
| `Work` | `Complex_Array` | none | Work space | at least `Vector_Work_Len (Top, N_Side)` |
| `Scratch` | `Real_Array` | none | Work space | at least `Spin_Scratch_Len (Top)` |
| `North`, `East` | `Real_Array` | unit of S divided by length | Result | length 12 N_Side^2 |

**Result:** The maps `North` and `East`.

**Errors:** As `Vector_Synthesis`, with no `curl`.

**Example:**

```ada
X.Gradient_Field (A, 1, 1.5, 2, North, East, Work, Scr, Status);
P (North (0)); New_Line;
```

```text
0.1301808516
```

### `Vector.Vector_Analysis`

**In plain words:** Gives the gradient and curl coefficients of a tangent field.

**Call:** `procedure Vector_Analysis (North, East : Real_Array; N_Side, Top : Natural; Radius : Real; Iterations : Natural; Gradient, Curl : in out Complex_Array; Work : in out Complex_Array; Scratch : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `North`, `East` | `Real_Array` | unit of the field | Components of the tangent field, pixels from the north | length 12 N_Side^2 |
| `Iterations` | `Natural` | none | Refinement steps | any |
| `Top` | `Natural` | none | Top degree | at most 4096 |
| `Radius` | `Real` | length | Radius of the sphere | finite, above 0 |
| `N_Side` | `Natural` | none | Grid size | 1 to 4096 |
| `Work` | `Complex_Array` | none | Work space | at least `Vector_Work_Len (Top, N_Side)` |
| `Scratch` | `Real_Array` | none | Work space | at least `Spin_Scratch_Len (Top)` |
| `Gradient`, `Curl` | `Complex_Array` | | Result | length (Top + 1)(Top + 2)/2 |

**Result:** The coefficients of S and T.

**Errors:** As `Vector_Synthesis`; `Invalid_Input` for `north` when a value of the field is not finite.

**Example:**

```ada
X.Vector_Analysis (Short, Short, 2, 1, 1.5, 8, G, C, Work, Scr, Status);
Put_Line (Message (Status));
```

```text
north: length 12, expected 48
```

### `Vector.Divergence`

**In plain words:** Gives the coefficients of the divergence of a tangent field.

**Call:** `procedure Divergence (North, East : Real_Array; N_Side, Top : Natural; Radius : Real; Iterations : Natural; Items : in out Complex_Array; Work : in out Complex_Array; Scratch : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `North`, `East` | `Real_Array` | unit of the field | Components of the tangent field, pixels from the north | length 12 N_Side^2 |
| `Iterations` | `Natural` | none | Refinement steps | any |
| `Top` | `Natural` | none | Top degree | at most 4096 |
| `Radius` | `Real` | length | Radius of the sphere | finite, above 0 |
| `N_Side` | `Natural` | none | Grid size | 1 to 4096 |
| `Work` | `Complex_Array` | none | Work space | at least `Vector_Work_Len (Top, N_Side)` |
| `Scratch` | `Real_Array` | none | Work space | at least `Spin_Scratch_Len (Top)` |
| `Items` | `Complex_Array` | field unit per length | Result | length (Top + 1)(Top + 2)/2 |

**Result:** The coefficients in `Items`.

**Errors:** As `Vector_Analysis`; `Length` for `out`.

**Example:**

```ada
X.Divergence (Short, Short, 2, 1, 1.5, 8, A, Work, Scr, Status);
Put_Line (Message (Status));
```

```text
north: length 12, expected 48
```

### `Vector.Vertical_Curl`

**In plain words:** Gives the coefficients of the vertical component of the curl of a tangent field.

**Call:** `procedure Vertical_Curl (North, East : Real_Array; N_Side, Top : Natural; Radius : Real; Iterations : Natural; Items : in out Complex_Array; Work : in out Complex_Array; Scratch : in out Real_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `North`, `East` | `Real_Array` | unit of the field | Components of the tangent field, pixels from the north | length 12 N_Side^2 |
| `Iterations` | `Natural` | none | Refinement steps | any |
| `Top` | `Natural` | none | Top degree | at most 4096 |
| `Radius` | `Real` | length | Radius of the sphere | finite, above 0 |
| `N_Side` | `Natural` | none | Grid size | 1 to 4096 |
| `Work` | `Complex_Array` | none | Work space | at least `Vector_Work_Len (Top, N_Side)` |
| `Scratch` | `Real_Array` | none | Work space | at least `Spin_Scratch_Len (Top)` |
| `Items` | `Complex_Array` | field unit per length | Result | length (Top + 1)(Top + 2)/2 |

**Result:** The coefficients in `Items`.

**Errors:** As `Vector_Analysis`; `Length` for `out`.

**Example:**

```ada
X.Vertical_Curl (Short, Short, 2, 1, 1.5, 8, A, Work, Scr, Status);
Put_Line (Message (Status));
```

```text
north: length 12, expected 48
```

### `Vector.Laplacian`

**In plain words:** Multiplies each coefficient by -l (l + 1) / Radius^2.

**Call:** `procedure Laplacian (Coefficients : in out Complex_Array; Top : Natural; Radius : Real; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Coefficients` | `Complex_Array` | unit of the field | Coefficients, changed in place | finite; length (Top + 1)(Top + 2)/2 |
| `Top` | `Natural` | none | Top degree | at most 4096 |
| `Radius` | `Real` | length | Radius of the sphere | finite, above 0 |

**Result:** Coefficients of the Laplacian.

**Errors:** `Invalid_Input` for `top`, `radius`, `coefficients`; `Length` for `coefficients`.

**Example:**

```ada
X.Laplacian (A, 1, 2.0, Status);
P (A (1).Re); New_Line;
```

```text
-0.5000000000
```

### `Vector.Inverse_Laplacian`

**In plain words:** Multiplies each coefficient by -Radius^2 / (l (l + 1)); degree 0 gives 0.

**Call:** `procedure Inverse_Laplacian (Coefficients : in out Complex_Array; Top : Natural; Radius : Real; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Coefficients` | `Complex_Array` | unit of the field | Coefficients, changed in place | finite; length (Top + 1)(Top + 2)/2 |
| `Top` | `Natural` | none | Top degree | at most 4096 |
| `Radius` | `Real` | length | Radius of the sphere | finite, above 0 |

**Result:** Coefficients of the inverse.

**Errors:** `Invalid_Input` for `top`, `radius`, `coefficients`; `Length` for `coefficients`.

**Example:**

```ada
X.Inverse_Laplacian (A, 1, 2.0, Status);
P (A (1).Re); New_Line;
```

```text
-2.0000000000
```

### `Vector.Gaussian_Smooth`

**In plain words:** Multiplies each coefficient by exp (-l (l + 1) Sigma^2 / (2 Radius^2)).

**Call:** `procedure Gaussian_Smooth (Coefficients : in out Complex_Array; Top : Natural; Radius : Real; Sigma : Real; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Coefficients` | `Complex_Array` | unit of the field | Coefficients, changed in place | finite; length (Top + 1)(Top + 2)/2 |
| `Top` | `Natural` | none | Top degree | at most 4096 |
| `Radius` | `Real` | length | Radius of the sphere | finite, above 0 |
| `Sigma` | `Real` | length | Smoothing length | finite, not negative |

**Result:** Smoothed coefficients.

**Errors:** `Invalid_Input` for `top`, `radius`, `coefficients` or `sigma`; `Length` for `coefficients`.

**Example:**

```ada
X.Gaussian_Smooth (A, 1, 1.0, 1.0, Status);
P (A (1).Re); New_Line;
```

```text
0.3678794412
```

### `Vector.Laplacian_U`

**In plain words:** Does `Laplacian` and gives the variance of each result.

**Call:** `procedure Laplacian_U (Coefficients : in out Complex_Array; Std_Dev : Real_Array; Top : Natural; Radius : Real; Uncertainty : in out Variance_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Coefficients` | `Complex_Array` | unit of the field | Coefficients, changed in place | finite; length (Top + 1)(Top + 2)/2 |
| `Top` | `Natural` | none | Top degree | at most 4096 |
| `Radius` | `Real` | length | Radius of the sphere | finite, above 0 |
| `Std_Dev` | `Real_Array` | as the field | One value, or 2 values for each coefficient | finite, not negative |
| `Uncertainty` | `Variance_Array` | square of the field unit | Result | same length as `Coefficients` |

**Result:** As `Laplacian`, and the variance of each coefficient (the real and imaginary parts; the covariance is 0).

**Errors:** As the plain form; `Invalid_Input` for `std_dev`; `Length` for `std_dev` or `uncertainty`.

**Example:**

```ada
X.Laplacian_U (A, [0.5], 1, 2.0, U, Status);
P (U (1).Re); New_Line;
```

```text
0.0625000000
```

### `Vector.Inverse_Laplacian_U`

**In plain words:** Does `Inverse_Laplacian` and gives the variance of each result.

**Call:** `procedure Inverse_Laplacian_U (Coefficients : in out Complex_Array; Std_Dev : Real_Array; Top : Natural; Radius : Real; Uncertainty : in out Variance_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Coefficients` | `Complex_Array` | unit of the field | Coefficients, changed in place | finite; length (Top + 1)(Top + 2)/2 |
| `Top` | `Natural` | none | Top degree | at most 4096 |
| `Radius` | `Real` | length | Radius of the sphere | finite, above 0 |
| `Std_Dev` | `Real_Array` | as the field | One value, or 2 values for each coefficient | finite, not negative |
| `Uncertainty` | `Variance_Array` | square of the field unit | Result | same length as `Coefficients` |

**Result:** As `Inverse_Laplacian`, and the variance of each coefficient (the real and imaginary parts; the covariance is 0).

**Errors:** As the plain form; `Invalid_Input` for `std_dev`; `Length` for `std_dev` or `uncertainty`.

**Example:**

```ada
X.Inverse_Laplacian_U (A, [0.5], 1, 2.0, U, Status);
P (U (1).Re); New_Line;
```

```text
1.0000000000
```

### `Vector.Gaussian_Smooth_U`

**In plain words:** Does `Gaussian_Smooth` and gives the variance of each result.

**Call:** `procedure Gaussian_Smooth_U (Coefficients : in out Complex_Array; Std_Dev : Real_Array; Top : Natural; Radius : Real, Sigma : Real; Uncertainty : in out Variance_Array; Status : out Error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Coefficients` | `Complex_Array` | unit of the field | Coefficients, changed in place | finite; length (Top + 1)(Top + 2)/2 |
| `Top` | `Natural` | none | Top degree | at most 4096 |
| `Radius` | `Real` | length | Radius of the sphere | finite, above 0 |
| `Sigma` | `Real` | length | Smoothing length | finite, not negative |
| `Std_Dev` | `Real_Array` | as the field | One value, or 2 values for each coefficient | finite, not negative |
| `Uncertainty` | `Variance_Array` | square of the field unit | Result | same length as `Coefficients` |

**Result:** As `Gaussian_Smooth`, and the variance of each coefficient (the real and imaginary parts; the covariance is 0).

**Errors:** As the plain form; `Invalid_Input` for `std_dev`; `Length` for `std_dev` or `uncertainty`.

**Example:**

```ada
X.Gaussian_Smooth_U (A, [0.5], 1, 1.0, 1.0, U, Status);
P (U (1).Re); New_Line;
```

```text
0.0338338208
```

## Errors

An error is a value of type `Error`. Its field `Kind` is one of `Ok`, `Invalid_Input`, `Length`, `Overflow` and `Write`. The function `Message` gives the text of the Rust `Display`. Each kind has these fields:

| Kind | Fields | Cause | Fix |
| --- | --- | --- | --- |
| `Ok` | none | No error | none |
| `Invalid_Input` | `Name`, `Reason` | An argument is outside its limits, or not finite | Change the argument that `Name` gives |
| `Length` | `Length_Name`, `Expected`, `Found` | An array has the wrong length | Give an array of the length `Expected` |
| `Overflow` | `Function_Name` | A result does not fit in `Natural` | Use smaller input |
| `Write` | none | A writer reported an error | Check the writer |

The library raises no exception for bad input. An output array is unchanged after an error.

## Number types

Each generic package works with `Float` (32 bits) and with `Long_Float` (64 bits). Inner sums of some functions run in `Long_Float` for both types. The doc comment of each package says which. The grid size, the degrees and the counts are `Natural` or `Integer`. The largest degree is `Max_Degree` (16384). Some functions have a lower limit (1024 for rotations, 4096 for spin transforms).

## Accuracy

The tests replay the fixture files of `tests/fixtures/` for `Float` and for `Long_Float`. For `Long_Float` each result is within `1e-14 (1 + |expected|)` of the fixture value, as in the Rust tests. For `Float` the limit is 64 times the machine epsilon of `Float`. The fixtures come from the generators in `tools/oracle`. The equal-area analysis is not an exact quadrature; `Spin_Analysis_Refined` reduces its error.

## Release notes

The port has the version of the Rust crate. Parts 1 to 7 of the Ada rows are done: the base and the errors, the spin functions, the rings, Legendre functions and quadrature, rotation, uncertainty, and this page with the example and the Alire text.

## Help

Read the comment above each procedure in the files of `ada/src/`. For other questions, see https://justanyone.com.

## Technical notes

**Tests.** The AUnit tests of `ada/tests/` replay the fixture files and hold every result within the tolerance of its row. The Ada steps of `tools/gate.sh` are: build with warnings as errors, `gnatformat --check`, `gnatcheck`, `gnatprove` on the SPARK units, and the AUnit tests for `Float` and `Long_Float`.

The test `Check_Example` keeps the code and the output of the Quick start equal to `ada/examples/ricemath_example.adb`. If one line of the output differs, the test fails and names the line. The test `Check_Functions` checks that this page has a section for each public subprogram of the packages.

**Alire.** The Alire index shows `description`, `long-description`, `website`, `authors`, `maintainers`, `licenses` and `tags` of `ada/alire.toml`.

---

https://justanyone.com


Not in this language: `synthesis`, `analysis`, `synthesis_u`, `analysis_u`, `synthesis_at` and `coefficient_index` of the real field. Use the `Spin` forms. See `docs/language-coverage.md`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sht/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
