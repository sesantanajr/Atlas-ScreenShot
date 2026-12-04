using System;
using System.IO;
using System.IO.Pipes;
using System.Threading;
using System.Threading.Tasks;

namespace Atlas.ScreenShot.Core
{
    /// <summary>
    /// Ensures a single running instance per user session and handles graceful shutdown (--quit)
    /// triggered by the MSI installer during silent upgrades or uninstallation.
    /// </summary>
    public sealed class SingleInstanceManager : IDisposable
    {
        private const string MutexName = @"Local\AtlasScreenShot_SingleInstance_Mutex";
        private const string PipeName = "AtlasScreenShot_IPC_Pipe";
        private const string QuitEventName = @"Global\AtlasScreenShot_GracefulQuit";
        private const string LocalQuitEventName = @"Local\AtlasScreenShot_GracefulQuit";

        private Mutex _mutex;
        private EventWaitHandle _quitEvent;
        private CancellationTokenSource _cts;
        public bool IsPrimary { get; private set; }

        public event Action<string> CommandReceived;

        public bool TryAcquire()
        {
            _mutex = new Mutex(true, MutexName, out bool createdNew);
            IsPrimary = createdNew;
            if (IsPrimary)
            {
                _cts = new CancellationTokenSource();
                try { _quitEvent = new EventWaitHandle(false, EventResetMode.ManualReset, QuitEventName); }
                catch { _quitEvent = new EventWaitHandle(false, EventResetMode.ManualReset, LocalQuitEventName); }

                // Always clear any stale ManualReset quit signal left over by a prior upgrade or --quit
                try { _quitEvent?.Reset(); } catch { }
                TryResetEvent(QuitEventName);
                TryResetEvent(LocalQuitEventName);

                Task.Run(() => ListenQuitEvent(_cts.Token));
                Task.Run(() => ListenPipe(_cts.Token));
            }
            return IsPrimary;
        }

        public static bool IsPrimaryInstanceRunning()
        {
            try
            {
                if (Mutex.TryOpenExisting(MutexName, out var existing))
                {
                    existing.Dispose();
                    return true;
                }
            }
            catch { }
            return false;
        }

        public static void SignalQuit()
        {
            TrySignalEvent(QuitEventName);
            TrySignalEvent(LocalQuitEventName);
            TrySendCommand("QUIT");
        }

        public static bool TrySendCommand(string command)
        {
            try
            {
                using (var client = new NamedPipeClientStream(".", PipeName, PipeDirection.Out))
                {
                    client.Connect(600);
                    using (var writer = new StreamWriter(client))
                    {
                        writer.WriteLine(command);
                        writer.Flush();
                    }
                    return true;
                }
            }
            catch
            {
                return false;
            }
        }

        private static void TrySignalEvent(string name)
        {
            try
            {
                using (var ev = EventWaitHandle.OpenExisting(name))
                    ev.Set();
            }
            catch { }
        }

        private static void TryResetEvent(string name)
        {
            try
            {
                using (var ev = EventWaitHandle.OpenExisting(name))
                    ev.Reset();
            }
            catch { }
        }

        private void ListenQuitEvent(CancellationToken token)
        {
            try
            {
                var handles = new WaitHandle[] { _quitEvent, token.WaitHandle };
                if (WaitHandle.WaitAny(handles) == 0)
                    CommandReceived?.Invoke("QUIT");
            }
            catch { }
        }

        private async Task ListenPipe(CancellationToken token)
        {
            while (!token.IsCancellationRequested)
            {
                try
                {
                    using (var server = new NamedPipeServerStream(PipeName, PipeDirection.In, 1, PipeTransmissionMode.Byte, PipeOptions.Asynchronous))
                    {
                        await Task.Factory.FromAsync(server.BeginWaitForConnection, server.EndWaitForConnection, null);
                        using (var reader = new StreamReader(server))
                        {
                            string cmd = await reader.ReadLineAsync();
                            if (!string.IsNullOrWhiteSpace(cmd))
                                CommandReceived?.Invoke(cmd.Trim());
                        }
                    }
                }
                catch
                {
                    if (!token.IsCancellationRequested)
                        await Task.Delay(250);
                }
            }
        }

        public void Dispose()
        {
            try { _cts?.Cancel(); } catch { }
            try { _quitEvent?.Dispose(); } catch { }
            if (IsPrimary && _mutex != null)
            {
                try { _mutex.ReleaseMutex(); } catch { }
            }
            _mutex?.Dispose();
        }
    }
}
