VI Save Transfer 1.0.0
======================

Moves GTA VI saves between your decrypted PS5 saves (GarlicTransfer) and the
CNF LARP launcher. One program, nothing to install; double-click
"VI Save Transfer.exe". Settings are kept in %APPDATA%\VI Save Transfer.

FIRST RUN: OPTIONS
  CNF launcher save folder    the folder with the SARCnnnn~... slots, e.g.
                              <CNF>\data\7952987A\saves\0009000000000001\00000000-0000-0000-0000-00007952987a
                              (choosing the CNF folder itself works: the slots are found inside it)
  Decrypted PS5 saves folder  the folder holding your decrypted PS5 save folders
                              (sdimg_SAVEDATASARC0002 and so on)
  PS5 to LARP output          straight into the CNF save folder (default), or a folder you choose
  LARP to PS5 output          where the PS5 save folders are written

PS5 TO LARP
  Lists every decrypted PS5 save. Tick one or more, press Convert. Each gets
  its own SARC number: its PS5 number if that slot is free, otherwise the
  lowest free one (the list shows which). Existing slots are never
  overwritten. Load them in game under Pause > Load Game, with
  $env:LARP_PATCH = "0x28d0d60=31c0c3:ffc9f7c1" in launch.ps1 as before.

LARP TO PS5
  Lists the LARP slots. Converted slots are written as decrypted PS5 save
  folders (sdimg_SAVEDATASARCnnnn: the SARC file, chives.dat, chives.json and
  sce_sys), the same layout GarlicTransfer gives, so it can encrypt and
  upload them. Numbers already used by your decrypted PS5 saves and the
  output folder are skipped. One of your decrypted PS5 saves is used as the
  template for sce_sys (param.sfo, keystone, icon).

  LIMIT: slots the game has saved itself are stored with the game's own
  encryption, which this tool can't read yet; they are listed greyed out as
  "Encrypted by the game". Slots made by PS5 to LARP convert until the game
  saves over them.

  UNTESTED: whether GarlicTransfer and the PS5 accept the converted folders.
  Try one save first, and keep a backup of your PS5 saves.

Each page has "Open output folder" next to Convert, and the Activity log at
the bottom lists every conversion (Copy puts it on the clipboard).

Windows may warn about an unknown publisher the first time (the program is
not signed): More info > Run anyway.
