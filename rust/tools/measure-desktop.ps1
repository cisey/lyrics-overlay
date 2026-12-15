# Sample an already-running desktop application. Does not launch or stop processes.
param(
    [Parameter(Mandatory=$true)][int]$ProcessId,
    [ValidateSet("Python","Rust")][string]$Edition,
    [ValidateSet("Idle","Playing","Paused")][string]$Scenario="Idle",
    [ValidateRange(10,600)][int]$Seconds=60,
    [string]$OutputPath="desktop-measurement.json"
)
$ErrorActionPreference="Stop"
$p=Get-Process -Id $ProcessId
$started=$p.StartTime
$logical=[Environment]::ProcessorCount
$timer=[System.Diagnostics.Stopwatch]::StartNew()
$previousTime=$timer.Elapsed.TotalSeconds
$previousCpu=$p.TotalProcessorTime.TotalSeconds
$samples=@()
for ($i=0;$i -lt $Seconds;$i++) {
    Start-Sleep -Seconds 1
    $p=Get-Process -Id $ProcessId
    if ($p.StartTime -ne $started) { throw "Process ID was reused." }
    $now=$timer.Elapsed.TotalSeconds
    $cpu=$p.TotalProcessorTime.TotalSeconds
    $samples+= [pscustomobject]@{
        elapsed_seconds=$now
        cpu_percent_one_core=100*($cpu-$previousCpu)/($now-$previousTime)
        cpu_percent_machine=100*($cpu-$previousCpu)/($now-$previousTime)/$logical
        working_set_bytes=$p.WorkingSet64
        private_bytes=$p.PrivateMemorySize64
    }
    $previousTime=$now
    $previousCpu=$cpu
}
$result=[ordered]@{
    edition=$Edition
    scenario=$Scenario
    process_name=$p.ProcessName
    logical_cpus=$logical
    os=[Environment]::OSVersion.VersionString
    sample_count=$samples.Count
    mean_cpu_percent_machine=($samples|Measure-Object cpu_percent_machine -Average).Average
    mean_working_set_mib=($samples|Measure-Object working_set_bytes -Average).Average/1MB
    peak_sampled_working_set_mib=($samples|Measure-Object working_set_bytes -Maximum).Maximum/1MB
    mean_private_mib=($samples|Measure-Object private_bytes -Average).Average/1MB
    samples=$samples
}
$result|ConvertTo-Json -Depth 5|Set-Content -Encoding utf8 $OutputPath
$result|ConvertTo-Json -Depth 5
