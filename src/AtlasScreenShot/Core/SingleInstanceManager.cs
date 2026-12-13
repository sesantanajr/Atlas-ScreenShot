using System;
using System.IO;
using System.IO.Pipes;
using System.Security.Principal;
using System.Text;
using System.Threading;
using System.Threading.Tasks;

namespace Atlas.ScreenShot.Core
{
    /// <summary>
    /// Session-isolated single-instance coordinator using abandoned-mutex-safe ownership acquisition
    /// and a CurrentUserOnly kernel-ACL named pipe with bounded payload reads.
    /// </summary>
    public sealed class SingleInstanceManager : IDisposable
    {
        private const string QuitEventName = @"Global\AtlasScreenShot_GracefulQuit";
        private const string LocalQuitEventName = @"Local\AtlasScreenShot_GracefulQuit";
        private const int MaxCommandBytes = 256;

        public static string CurrentUserSidToken
        {
            get
            {
                try { return WindowsIdentity.GetCurrent()?.User?.Value ?? "Default"; }
                catch { return "Default"; }
            }
        }

        public static string PrimaryMutexName => $@"Local\AtlasScreenShot_Primary_{CurrentUserSidToken}";
        public static string ScopedPipeName => $"AtlasScreenShot_IPC_{CurrentUserSidToken}";

        private Mutex _mutex;
        private EventWaitHandle _quitEvent;
        private CancellationTokenSource _cts;
        public bool IsPrimary { get; private set; }

        public event Action<string> CommandReceived;

        public bool TryAcquire() => TryAcquire(0);

        /// <param name="waitMilliseconds">How long to wait for a previous instance to exit (used right after a
        /// portable update, when the new process starts before the old one has released the mutex).</param>
        public bool TryAcquire(int waitMilliseconds)
        {
            _mutex = new Mutex(false, PrimaryMutexName);
            try
            {
                IsPrimary = _mutex.WaitOne(Math.Max(0, waitMilliseconds), false);
            }
            catch (AbandonedMutexException)
            {
                // Previous instance was forcibly killed (e.g., Task Manager TerminateProcess).
                // Catching AbandonedMutexException transfers ownership cleanly to this instance!
                IsPrimary = true;
            }

            if (IsPrimary)
            {
                _cts = new CancellationTokenSource();
                try { _quitEvent = new EventWaitHandle(false, EventResetMode.ManualReset, QuitEventName); }
                catch { _quitEvent = new EventWaitHandle(false, EventResetMode.ManualReset, LocalQuitEventName); }

                try { _quitEvent?.Reset(); } catch { }
                TryResetEvent(QuitEventName);
                TryResetEvent(LocalQuitEventName);

                Task.Run(() => ListenQuitEvent(_cts.Token));
                Task.Run(() => ListenPipe(_cts.Token));
            }
            return IsPrimary;
        }

        /// <summary>
        /// Checks whether any live thread (including the caller's own thread) actively owns the primary mutex right now.
        /// Probes from a dedicated short-lived OS thread because Win32 named mutexes are recursive on the owning thread,
        /// while also handling AbandonedMutexException when a previous owner was forcibly killed in Task Manager.
        /// </summary>
        public static bool IsPrimaryInstanceRunning()
        {
            bool running = false;
            try
            {
                var probeThread = new Thread(() =>
                {
                    try
                    {
                        using (var probe = new Mutex(false, PrimaryMutexName))
                        {
                            bool weAcquired;
                            try { weAcquired = probe.WaitOne(0, false); }
                            catch (AbandonedMutexException) { weAcquired = true; }

                            if (weAcquired)
                            {
                                try { probe.ReleaseMutex(); } catch { }
                                running = false;
                            }
                            else
                            {
                                running = true;
                            }
                        }
                    }
                    catch
                    {
                        running = false;
                    }
                })
                {
                    IsBackground = true,
                    Name = "AtlasMutexProbe"
                };
                probeThread.Start();
                probeThread.Join(1000);
            }
            catch
            {
                return false;
            }
            return running;
        }

        public static void SignalQuit()
        {
            TrySignalEvent(QuitEventName);
            TrySignalEvent(LocalQuitEventName);
            TrySendCommand("QUIT");
        }

        public static bool TrySendCommand(string command)
        {
            if (string.IsNullOrWhiteSpace(command) || command.Length > 128) return false;
            try
            {
                using (var client = new NamedPipeClientStream(".", ScopedPipeName, PipeDirection.Out, PipeOptions.CurrentUserOnly))
                {
                    client.Connect(500);
                    byte[] payload = Encoding.UTF8.GetBytes(command.Trim() + "\n");
                    client.Write(payload, 0, payload.Length);
                    client.Flush();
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
            while (!token.IsCancellationRequested)
            {
                try
                {
                    var handles = new WaitHandle[] { _quitEvent, token.WaitHandle };
                    if (WaitHandle.WaitAny(handles) == 0)
                    {
                        try { _quitEvent?.Reset(); } catch { }
                        TryResetEvent(QuitEventName);
                        TryResetEvent(LocalQuitEventName);
                        CommandReceived?.Invoke("QUIT");
                        Thread.Sleep(150);
                    }
                    else
                    {
                        break;
                    }
                }
                catch
                {
                    break;
                }
            }
        }

        private async Task ListenPipe(CancellationToken token)
        {
            byte[] buffer = new byte[MaxCommandBytes];
            while (!token.IsCancellationRequested)
            {
                try
                {
                    using (var server = new NamedPipeServerStream(
                        ScopedPipeName,
                        PipeDirection.In,
                        1,
                        PipeTransmissionMode.Byte,
                        PipeOptions.Asynchronous | PipeOptions.CurrentUserOnly))
                    {
                        await server.WaitForConnectionAsync(token).ConfigureAwait(false);
                        using (var readCts = CancellationTokenSource.CreateLinkedTokenSource(token))
                        {
                            readCts.CancelAfter(1500);
                            int read = await server.ReadAsync(buffer, 0, buffer.Length, readCts.Token).ConfigureAwait(false);
                            if (read > 0)
                            {
                                string cmd = Encoding.UTF8.GetString(buffer, 0, read).Trim();
                                int nl = cmd.IndexOfAny(new[] { '\r', '\n' });
                                if (nl >= 0) cmd = cmd.Substring(0, nl).Trim();
                                if (!string.IsNullOrEmpty(cmd))
                                    CommandReceived?.Invoke(cmd);
                            }
                        }
                    }
                }
                catch
                {
                    if (!token.IsCancellationRequested)
                        await Task.Delay(200).ConfigureAwait(false);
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
