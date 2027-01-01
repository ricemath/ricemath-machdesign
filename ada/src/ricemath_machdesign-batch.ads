--  Array calls reuse the scalar formulas and their result records.
with Ricemath_Machdesign.Checks;
with Ricemath_Machdesign.Settings;

package Ricemath_Machdesign.Batch is

   subtype Values is Checks.Values;
   type Result_Array is array (Positive range <>) of Result;
   --  Inputs and Output must have equal lengths; bounds may differ.
   --  A length mismatch leaves Output unchanged and gives Out_Of_Range
   --  with the input name. Otherwise every element receives the scalar
   --  Result (including its error), and processing continues after errors.
   --  Status is the first error, or Ok. First_Bad is its Output index,
   --  or 0 when no element failed (also 0 for a length mismatch).

   procedure Octahedral_Shear_Stress_Batch
     (S1, S2, S3 : Values;
      Output : in out Result_Array;
      Status : out Result; First_Bad : out Natural);

   procedure Tresca_Stress_Batch
     (S1, S2, S3 : Values;
      Output : in out Result_Array;
      Status : out Result; First_Bad : out Natural);

   procedure Helical_Spring_Stress_Batch
     (Force, D_Mean, D : Values;
      Output : in out Result_Array;
      Status : out Result; First_Bad : out Natural);

   procedure Helical_Spring_Rate_Batch
     (G, D, D_Mean, Na : Values;
      Output : in out Result_Array;
      Status : out Result; First_Bad : out Natural);

   procedure Bolt_Torque_Batch
     (K, D, Force : Values;
      Output : in out Result_Array;
      Status : out Result; First_Bad : out Natural);

   procedure Gear_Tooth_Bending_Stress_Batch
     (Wt, B, M, Y, K : Values;
      Output : in out Result_Array;
      Status : out Result; First_Bad : out Natural);

   procedure Endurance_Limit_Estimate_Batch
     (S : Settings.Settings_Record;
      Sut : Values;
      Output : in out Result_Array;
      Status : out Result; First_Bad : out Natural);

end Ricemath_Machdesign.Batch;
