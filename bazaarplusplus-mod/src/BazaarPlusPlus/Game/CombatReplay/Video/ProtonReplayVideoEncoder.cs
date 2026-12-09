#nullable enable
using System.Buffers.Binary;
using System.Diagnostics;
using System.Net.Sockets;
using BazaarPlusPlus.Infrastructure;
using BazaarPlusPlus.Infrastructure.Logging;

namespace BazaarPlusPlus.Game.CombatReplay.Video;

internal sealed class ProtonReplayVideoEncoder : IDisposable
{
    internal delegate int ReadFrame(
        byte[] pixels,
        out long firstFrame,
        out int frameCount,
        out long readbackUs,
        out long copyUs
    );

    private readonly ProtonReplayHost _host;
    private readonly Task<long> _sender;
    private readonly ReplayVideoCopyTimingAccumulator _readback = new();
    private readonly ReplayVideoCopyTimingAccumulator _copy = new();
    private readonly ReplayVideoCopyTimingAccumulator _send = new();
    private volatile bool _sendingComplete;
    private volatile bool _disposed;

    internal ProtonReplayVideoEncoder(
        string recordingId,
        string outputPath,
        int bitrateKbps,
        int frameLength,
        ReadFrame read
    )
    {
        _host = new ProtonReplayHost(
            $"record\t{ProtonReplayHost.RelativePath(outputPath)}\t{bitrateKbps}",
            15000
        );
        try
        {
            if (_host.ReadReply() != "ready")
                throw new IOException("The Linux hardware encoder did not accept the recording.");
            _sender = Task.Run(() => Send(recordingId, read, frameLength));
        }
        catch
        {
            _host.Dispose();
            throw;
        }
    }

    internal bool Failed => _sender.IsFaulted;

    private long Send(string recordingId, ReadFrame read, int frameLength)
    {
        var stream = _host.Stream;
        var pixels = new byte[frameLength];
        var header = new byte[12];
        while (!_disposed)
        {
            var result = read(
                pixels,
                out var first,
                out var count,
                out var readbackUs,
                out var copyUs
            );
            if (result < 0)
                throw new IOException("Native NV12 readback failed.");
            if (result == 0)
            {
                if (_sendingComplete)
                    break;
                Thread.Sleep(1);
                continue;
            }

            BinaryPrimitives.WriteInt64LittleEndian(header, first);
            BinaryPrimitives.WriteInt32LittleEndian(header.AsSpan(8), count);
            _readback.ObserveMicroseconds(readbackUs);
            _copy.ObserveMicroseconds(copyUs);
            var sendStarted = Stopwatch.GetTimestamp();
            stream.Write(header, 0, header.Length);
            stream.Write(pixels, 0, pixels.Length);
            _send.ObserveSince(sendStarted);
        }

        if (_disposed)
            return 0;

        BinaryPrimitives.WriteInt64LittleEndian(header, -1);
        BinaryPrimitives.WriteInt32LittleEndian(header.AsSpan(8), 0);
        stream.Write(header, 0, header.Length);
        _host.CompleteInput();
        var reply = _host.ReadReply();
        if (
            !reply.StartsWith("done\t", StringComparison.Ordinal)
            || !long.TryParse(reply.Substring(5), out var frames)
        )
            throw new IOException("Invalid reply from the Linux hardware encoder.");
        BppLog.DebugEvent(
            new BppLogEvent(
                BppLogFeatureScope.CombatReplay,
                "combat_replay.video_capture.native_pipeline_observed"
            ),
            () =>
                [
                    ("recording_id", recordingId, BppLogCorrelationPolicy.Short),
                    ("stage", "proton_nv12_sent"),
                    ("readback_ready_p95_us", _readback.P95Microseconds),
                    ("cpu_copy_p95_us", _copy.P95Microseconds),
                    ("socket_write_p95_us", _send.P95Microseconds),
                    ("output_frames", frames),
                ]
        );
        return frames;
    }

    internal ReplayVideoEncoderCompletionOutcome Finish(TimeSpan timeout)
    {
        _sendingComplete = true;
        try
        {
            if (!_sender.Wait(timeout > TimeSpan.Zero ? timeout : TimeSpan.Zero))
                throw new TimeoutException("Timed out waiting for the Linux hardware encoder.");
            return ReplayVideoEncoderCompletionOutcome.Success(string.Empty) with
            {
                OutputFrames = _sender.Result,
            };
        }
        catch (Exception ex) when (ex is TimeoutException or AggregateException)
        {
            var failure = ex.GetBaseException();
            return ReplayVideoEncoderCompletionOutcome.Failure(
                ReplayVideoEncoderFailureReasonCode.WriterCrashed,
                null,
                failure.Message,
                failure
            );
        }
    }

    public void Dispose()
    {
        _disposed = true;
        _host.Dispose();
        try
        {
            _sender.GetAwaiter().GetResult();
        }
        catch (Exception ex) when (ex is IOException or SocketException or ObjectDisposedException)
        {
            // Failure is reported through Finish. Closing the stream also unblocks an aborted sender.
        }
    }
}
