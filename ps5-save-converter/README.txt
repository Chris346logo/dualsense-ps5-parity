PS5 -> LARP save converter  (drag-and-drop)
===========================================

WHAT IT DOES
  Converts a decrypted PS5 GTA VI save into an Xbox-format save slot and
  writes it straight into your LARP saves folder as the next free SARCnnnn
  slot. It never overwrites an existing save.

ONE-TIME SETUP
  1. Node.js must be installed (https://nodejs.org). Check: open a terminal,
     run  node --version .
  2. Open Convert-PS5Save.cmd in Notepad and check the LARP_SAVES line points
     at your saves folder (the one that contains the SARCnnnn~... folders).
     Default is:
       C:\path\to\CNF\data\7952987A\saves\0009000000000001\00000000-0000-0000-0000-00007952987a
     If yours differs, fix it and save.

HOW TO USE
  Drag a decrypted PS5 save FOLDER onto  Convert-PS5Save.cmd .
  (The folder that contains chives.dat and the SARCxxxx save file -- i.e. one
   of the  sdimg_SAVEDATASARCxxxx  folders your PS5 decrypt produced.)
  It prints the slot it created, e.g.  "VCIA Takedown" -> slot SARC0006 .

  Then launch GTA6 in LARP with the patch env var set (same as always):
       $env:LARP_PATCH = "0x28d0d60=31c0c3:ffc9f7c1"
  The save appears under Load Game.

NOTES
  - The display name (e.g. "The End of the Road") is read automatically from
    the PS5 save's chives.dat.
  - The template header is taken automatically from one of your existing LARP
    saves, so it keeps matching your game build across updates. (A bundled
    template in template\ is used only if no existing save is found.)
  - To undo a conversion, just delete the SARCnnnn~... folder it created.
  - If the game says "Couldn't load", the PS5 save is from a different game
    update than your Xbox build.
  - Files: Convert-PS5Save.cmd (run this), ps5-to-larp.js (the logic),
    template\ (fallback header). Keep them together in one folder.
