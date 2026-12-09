#nullable enable
using System.Net;
using System.Net.Sockets;
using System.Text;

namespace BazaarPlusPlus.Game.CombatReplay.Video;

internal sealed class ProtonReplayHost : IDisposable
{
    private readonly TcpClient _client = new();
    private StreamReader? _reader;

    internal ProtonReplayHost(string command, int timeoutMs)
    {
        try
        {
            var path = Path.Combine(
                BepInEx.Paths.GameRootPath,
                "BepInEx",
                "tools",
                "replay-encoder.endpoint"
            );
            var endpoint = File.ReadAllText(path).Trim().Split('\t');
            if (endpoint.Length != 2 || !ushort.TryParse(endpoint[0], out var port) || port == 0)
                throw new IOException("Invalid Linux replay recording endpoint.");
            _client.SendTimeout = timeoutMs;
            _client.ReceiveTimeout = timeoutMs;
            _client.Connect(IPAddress.Loopback, port);
            _reader = new StreamReader(Stream, Encoding.UTF8);
            var header = Encoding.UTF8.GetBytes($"{endpoint[1]}\t{command}\n");
            Stream.Write(header, 0, header.Length);
        }
        catch
        {
            _client.Dispose();
            throw;
        }
    }

    internal NetworkStream Stream => _client.GetStream();

    internal void CompleteInput() => _client.Client.Shutdown(SocketShutdown.Send);

    internal string ReadReply()
    {
        var reply =
            _reader!.ReadLine()
            ?? throw new IOException("The Linux replay recording host disconnected.");
        if (reply.StartsWith("error\t", StringComparison.Ordinal))
            throw new IOException(reply.Substring(6));
        return reply;
    }

    internal static bool TryGetAvailability(out string? reason)
    {
        if (!WindowsMediaFoundationVideoEncoder.CanReadNv12(out reason))
            return false;
        try
        {
            using var host = new ProtonReplayHost("probe", 300);
            if (host.ReadReply() != "ready")
                throw new IOException("The Linux replay recording host is not ready.");
        }
        catch (Exception ex)
            when (ex is IOException or SocketException or UnauthorizedAccessException)
        {
            reason = ex.Message;
            return false;
        }

        reason = null;
        return true;
    }

    internal static string RelativePath(string path) =>
        $"{Path.GetFileName(Path.GetDirectoryName(path))}/{Path.GetFileName(path)}";

    public void Dispose() => _client.Dispose();
}
