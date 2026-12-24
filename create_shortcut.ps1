# SPDX-License-Identifier: GPL-3.0-only
# Copyright © 2026 Lumin0usX

param([Parameter(Mandatory)][string]$Target, [Parameter(Mandatory)][string]$Folder)

$ErrorActionPreference = 'Stop'
# WScript.Shell reduces paths to the system code page, which breaks the app
# name and Thai folders. IShellLinkW and IPersistFile keep them as Unicode.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.ComTypes;

[ComImport, Guid("00021401-0000-0000-C000-000000000046")]
class ShellLink { }

[ComImport, InterfaceType(ComInterfaceType.InterfaceIsIUnknown), Guid("000214F9-0000-0000-C000-000000000046")]
interface IShellLinkW {
    // The unused methods only hold their places in the COM method table.
    void GetPath(); void GetIDList(); void SetIDList(); void GetDescription(); void SetDescription(); void GetWorkingDirectory();
    void SetWorkingDirectory([MarshalAs(UnmanagedType.LPWStr)] string folder);
    void GetArguments(); void SetArguments(); void GetHotkey(); void SetHotkey(); void GetShowCmd(); void SetShowCmd();
    void GetIconLocation(); void SetIconLocation(); void SetRelativePath(); void Resolve();
    void SetPath([MarshalAs(UnmanagedType.LPWStr)] string file);
}

public static class NuvelShortcut {
    public static void Save(string shortcut, string target, string folder) {
        var link = (IShellLinkW)new ShellLink();
        link.SetPath(target);
        link.SetWorkingDirectory(folder);
        ((IPersistFile)link).Save(shortcut, true);
    }
}
'@
$Shortcut = Join-Path $Folder "N$([char]0x00DC)VEL Studio.lnk"
[NuvelShortcut]::Save($Shortcut, $Target, (Split-Path -Parent $Target))
