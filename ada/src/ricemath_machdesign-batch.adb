with Ricemath_Machdesign.Bolt;
with Ricemath_Machdesign.Drive;
with Ricemath_Machdesign.Fatigue;
with Ricemath_Machdesign.Spring;
with Ricemath_Machdesign.Stress;

package body Ricemath_Machdesign.Batch is

   procedure Store
     (Item : Result; Index : Positive; Output : in out Result_Array;
      Status : in out Result; First_Bad : in out Natural)
   is
   begin
      Output (Index) := Item;
      if Item.Status /= Ok and then First_Bad = 0 then
         Status := Item;
         First_Bad := Index;
      end if;
   end Store;

   procedure Octahedral_Shear_Stress_Batch
     (S1, S2, S3 : Values;
      Output : in out Result_Array;
      Status : out Result; First_Bad : out Natural)
   is
   begin
      Status := Make_Ok (0.0);
      First_Bad := 0;
      if S1'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "s1");
         return;
      end if;
      if S2'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "s2");
         return;
      end if;
      if S3'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "s3");
         return;
      end if;
      for Offset in 0 .. Output'Length - 1 loop
         Store
           (Stress.Octahedral_Shear_Stress
              (S1 (S1'First + Offset), S2 (S2'First + Offset), S3 (S3'First + Offset)),
            Output'First + Offset, Output, Status, First_Bad);
      end loop;
   end Octahedral_Shear_Stress_Batch;

   procedure Tresca_Stress_Batch
     (S1, S2, S3 : Values;
      Output : in out Result_Array;
      Status : out Result; First_Bad : out Natural)
   is
   begin
      Status := Make_Ok (0.0);
      First_Bad := 0;
      if S1'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "s1");
         return;
      end if;
      if S2'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "s2");
         return;
      end if;
      if S3'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "s3");
         return;
      end if;
      for Offset in 0 .. Output'Length - 1 loop
         Store
           (Stress.Tresca_Stress
              (S1 (S1'First + Offset), S2 (S2'First + Offset), S3 (S3'First + Offset)),
            Output'First + Offset, Output, Status, First_Bad);
      end loop;
   end Tresca_Stress_Batch;

   procedure Helical_Spring_Stress_Batch
     (Force, D_Mean, D : Values;
      Output : in out Result_Array;
      Status : out Result; First_Bad : out Natural)
   is
   begin
      Status := Make_Ok (0.0);
      First_Bad := 0;
      if Force'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "force");
         return;
      end if;
      if D_Mean'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "d_mean");
         return;
      end if;
      if D'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "d");
         return;
      end if;
      for Offset in 0 .. Output'Length - 1 loop
         Store
           (Spring.Helical_Spring_Stress
              (Force (Force'First + Offset), D_Mean (D_Mean'First + Offset), D (D'First + Offset)),
            Output'First + Offset, Output, Status, First_Bad);
      end loop;
   end Helical_Spring_Stress_Batch;

   procedure Helical_Spring_Rate_Batch
     (G, D, D_Mean, Na : Values;
      Output : in out Result_Array;
      Status : out Result; First_Bad : out Natural)
   is
   begin
      Status := Make_Ok (0.0);
      First_Bad := 0;
      if G'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "g");
         return;
      end if;
      if D'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "d");
         return;
      end if;
      if D_Mean'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "d_mean");
         return;
      end if;
      if Na'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "na");
         return;
      end if;
      for Offset in 0 .. Output'Length - 1 loop
         Store
           (Spring.Helical_Spring_Rate
              (G (G'First + Offset), D (D'First + Offset), D_Mean (D_Mean'First + Offset), Na (Na'First + Offset)),
            Output'First + Offset, Output, Status, First_Bad);
      end loop;
   end Helical_Spring_Rate_Batch;

   procedure Bolt_Torque_Batch
     (K, D, Force : Values;
      Output : in out Result_Array;
      Status : out Result; First_Bad : out Natural)
   is
   begin
      Status := Make_Ok (0.0);
      First_Bad := 0;
      if K'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "k");
         return;
      end if;
      if D'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "d");
         return;
      end if;
      if Force'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "force");
         return;
      end if;
      for Offset in 0 .. Output'Length - 1 loop
         Store
           (Bolt.Bolt_Torque
              (K (K'First + Offset), D (D'First + Offset), Force (Force'First + Offset)),
            Output'First + Offset, Output, Status, First_Bad);
      end loop;
   end Bolt_Torque_Batch;

   procedure Gear_Tooth_Bending_Stress_Batch
     (Wt, B, M, Y, K : Values;
      Output : in out Result_Array;
      Status : out Result; First_Bad : out Natural)
   is
   begin
      Status := Make_Ok (0.0);
      First_Bad := 0;
      if Wt'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "wt");
         return;
      end if;
      if B'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "b");
         return;
      end if;
      if M'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "m");
         return;
      end if;
      if Y'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "y");
         return;
      end if;
      if K'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "k");
         return;
      end if;
      for Offset in 0 .. Output'Length - 1 loop
         Store
           (Drive.Gear_Tooth_Bending_Stress
              (Wt (Wt'First + Offset), B (B'First + Offset), M (M'First + Offset), Y (Y'First + Offset), K (K'First + Offset)),
            Output'First + Offset, Output, Status, First_Bad);
      end loop;
   end Gear_Tooth_Bending_Stress_Batch;

   procedure Endurance_Limit_Estimate_Batch
     (S : Settings.Settings_Record;
      Sut : Values;
      Output : in out Result_Array;
      Status : out Result; First_Bad : out Natural)
   is
   begin
      Status := Make_Ok (0.0);
      First_Bad := 0;
      if Sut'Length /= Output'Length then
         Status := Make_Error (Out_Of_Range, "sut");
         return;
      end if;
      for Offset in 0 .. Output'Length - 1 loop
         Store
           (Fatigue.Endurance_Limit_Estimate_With
              (S, Sut (Sut'First + Offset)),
            Output'First + Offset, Output, Status, First_Bad);
      end loop;
   end Endurance_Limit_Estimate_Batch;

end Ricemath_Machdesign.Batch;
