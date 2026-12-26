param(
    [string] $Driver,
    [string] $Scenario,
    [string] $Attempt,
    [string] $Mode
)

$ErrorActionPreference = 'Stop'

# Keep a non-inheritable job handle in this process. Closing it stops every
# process in the job, including when the Rust parent terminates this process.
$source = @'
using System;
using System.Runtime.InteropServices;

public static class BrowserJob {
    [StructLayout(LayoutKind.Sequential)]
    struct BasicLimits {
        public long PerProcessUserTimeLimit, PerJobUserTimeLimit;
        public uint LimitFlags;
        public UIntPtr MinimumWorkingSetSize, MaximumWorkingSetSize;
        public uint ActiveProcessLimit;
        public UIntPtr Affinity;
        public uint PriorityClass, SchedulingClass;
    }

    [StructLayout(LayoutKind.Sequential)]
    struct ExtendedLimits {
        public BasicLimits Basic;
        public ulong ReadOperations, WriteOperations, OtherOperations;
        public ulong ReadBytes, WriteBytes, OtherBytes;
        public UIntPtr ProcessMemory, JobMemory, PeakProcessMemory, PeakJobMemory;
    }

    [DllImport("kernel32.dll")]
    static extern IntPtr CreateJobObject(IntPtr attributes, string name);

    [DllImport("kernel32.dll")]
    static extern bool SetInformationJobObject(IntPtr job, int type, ref ExtendedLimits info, uint size);

    [DllImport("kernel32.dll")]
    static extern IntPtr GetCurrentProcess();

    [DllImport("kernel32.dll")]
    static extern bool AssignProcessToJobObject(IntPtr job, IntPtr process);

    [DllImport("kernel32.dll")]
    static extern bool CloseHandle(IntPtr handle);

    public static bool Enter() {
        IntPtr job = CreateJobObject(IntPtr.Zero, null);
        if (job == IntPtr.Zero) return false;

        const int JobObjectExtendedLimitInformation = 9;
        const uint JobObjectLimitKillOnJobClose = 0x2000;
        ExtendedLimits limits = new ExtendedLimits();
        limits.Basic.LimitFlags = JobObjectLimitKillOnJobClose;
        if (SetInformationJobObject(job, JobObjectExtendedLimitInformation, ref limits,
               (uint)Marshal.SizeOf(limits)) && AssignProcessToJobObject(job, GetCurrentProcess()))
            return true;

        CloseHandle(job);
        return false;
    }
}
'@

try {
    Add-Type -TypeDefinition $source
    if (-not [BrowserJob]::Enter()) { exit 2 }

    $node = Get-Command node.exe -CommandType Application | Select-Object -First 1
    $start = New-Object System.Diagnostics.ProcessStartInfo
    $start.FileName = $node.Path
    $start.Arguments = '"' + $Driver + '" ' + $Scenario + ' ' + $Attempt + ' ' + $Mode
    $start.UseShellExecute = $false
    $worker = [System.Diagnostics.Process]::Start($start)
    $worker.WaitForExit()
    $status = $worker.ExitCode
    $worker.Dispose()
    exit $status
} catch {
    exit 2
}
