// NALA-CV-tUnEr Native Windows Launcher (C# / Win32 — Zero Python, Zero Electron)
// Spawns bundled `nala-cv-tuner-rs.exe` hidden on 127.0.0.1:18740 and opens native Edge App-Mode window.
using System;
using System.Diagnostics;
using System.IO;
using System.Net.Http;
using System.Threading;

internal static class NalaCvTunerLauncher
{
    [STAThread]
    private static void Main()
    {
        string baseDir = AppDomain.CurrentDomain.BaseDirectory;
        string rustBin = Path.Combine(baseDir, "nala-cv-tuner-rs.exe");
        string port = Environment.GetEnvironmentVariable("NALA_CV_PORT") ?? "18740";
        string url = "http://127.0.0.1:" + port + "/";

        Process backend = null;
        if (File.Exists(rustBin))
        {
            var psi = new ProcessStartInfo
            {
                FileName = rustBin,
                Arguments = "serve --host 127.0.0.1 --port " + port,
                UseShellExecute = false,
                CreateNoWindow = true,
                WorkingDirectory = baseDir
            };
            backend = Process.Start(psi);
        }

        using (var http = new HttpClient { Timeout = TimeSpan.FromMilliseconds(350) })
        {
            for (int i = 0; i < 30; i++)
            {
                try
                {
                    var resp = http.GetAsync("http://127.0.0.1:" + port + "/health").GetAwaiter().GetResult();
                    if (resp.IsSuccessStatusCode) break;
                }
                catch { }
                Thread.Sleep(100);
            }
        }

        string edge = @"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe";
        if (!File.Exists(edge)) edge = @"C:\Program Files\Microsoft\Edge\Application\msedge.exe";

        if (File.Exists(edge))
        {
            var ui = Process.Start(new ProcessStartInfo
            {
                FileName = edge,
                Arguments = "--app=" + url + " --window-size=1380,880",
                UseShellExecute = false
            });
            ui?.WaitForExit();
        }
        else
        {
            Process.Start(new ProcessStartInfo { FileName = url, UseShellExecute = true });
            Thread.Sleep(2000);
        }

        try { if (backend != null && !backend.HasExited) backend.Kill(); } catch { }
    }
}
