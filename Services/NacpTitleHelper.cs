using System;
using System.Collections.Generic;
using System.IO;
using System.IO.Compression;
using System.Text;

namespace StormSwitchBox.Services
{
    public sealed class NacpParsedTitles
    {
        public string RuTitle { get; init; } = string.Empty;
        public string EnTitle { get; init; } = string.Empty;
        public string AnyTitle { get; init; } = string.Empty;
        public string RuPublisher { get; init; } = string.Empty;
        public string EnPublisher { get; init; } = string.Empty;
        public string AnyPublisher { get; init; } = string.Empty;
        public string DisplayVersion { get; init; } = string.Empty;
        public bool WasCompressed { get; init; }
        public string[] Titles { get; init; } = Array.Empty<string>();
        public string[] Publishers { get; init; } = Array.Empty<string>();
    }

    public static class NacpTitleHelper
    {
        private const int TitleEntrySize = 0x300;
        private const int TitleNameMaxBytes = 0x200;
        private const int PublisherOffset = 0x200;
        private const int PublisherMaxBytes = 0x100;
        private const int StandardTableBytes = 0x3000;
        private const int MaxDecompressedBytes = 0xC000;
        private const int DisplayVersionOffset = 0x3060;
        private const int DisplayVersionMaxBytes = 0x10;

        private static readonly int[] SlotOrder = { 11, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13, 14, 15 };

        public static bool ContainsCyrillic(string? s)
        {
            if (string.IsNullOrEmpty(s)) return false;
            foreach (char c in s)
            {
                if ((c >= 'А' && c <= 'я') || c == 'Ё' || c == 'ё')
                    return true;
            }
            return false;
        }

        public static bool HasGarbageCharacters(string? s)
        {
            if (string.IsNullOrEmpty(s)) return false;
            foreach (char c in s)
            {
                if (c == '\uFFFD' || c == '✦' || char.IsControl(c))
                    return true;
            }
            return false;
        }

        public static string CleanString(string? raw)
        {
            if (string.IsNullOrWhiteSpace(raw)) return string.Empty;
            string trimmed = raw.Trim('\0', ' ', '\r', '\n', '\t');
            if (string.IsNullOrWhiteSpace(trimmed) || HasGarbageCharacters(trimmed))
                return string.Empty;
            return trimmed;
        }

        private static string ReadUtf8NullTerminated(byte[] buffer, int offset, int maxLen)
        {
            if (buffer == null || offset < 0 || offset >= buffer.Length || maxLen <= 0)
                return string.Empty;

            int limit = Math.Min(maxLen, buffer.Length - offset);
            int len = 0;
            while (len < limit && buffer[offset + len] != 0)
                len++;

            if (len == 0) return string.Empty;
            string decoded = Encoding.UTF8.GetString(buffer, offset, len);
            return CleanString(decoded);
        }

        private static bool NeedsDecompressionCheck(byte[] nacpBytes)
        {
            int limit = Math.Min(TitleNameMaxBytes, nacpBytes.Length);
            int len = 0;
            while (len < limit && nacpBytes[len] != 0)
                len++;

            if (len == 0)
                return nacpBytes.Length > 2 && nacpBytes[2] != 0;

            if (nacpBytes[0] > 0x7F || (len >= 2 && nacpBytes[1] < 0x20))
                return true;

            string rawSlot0 = Encoding.UTF8.GetString(nacpBytes, 0, len).Trim('\0', ' ', '\r', '\n', '\t');
            return string.IsNullOrEmpty(rawSlot0) || HasGarbageCharacters(rawSlot0);
        }

        public static bool TryDecompressCompressedTitleTable(byte[]? nacpBytes, out byte[] titleTable)
        {
            titleTable = Array.Empty<byte>();
            if (nacpBytes == null || nacpBytes.Length < 0x3080)
                return false;

            ushort compLen = BitConverter.ToUInt16(nacpBytes, 0);
            if (compLen < 4 || compLen > 0x2FFE || 2 + compLen > nacpBytes.Length)
                return false;

            if (!NeedsDecompressionCheck(nacpBytes))
                return false;

            try
            {
                using var input = new MemoryStream(nacpBytes, 2, compLen, writable: false);
                using var deflate = new DeflateStream(input, CompressionMode.Decompress);
                using var output = new MemoryStream();
                byte[] buf = new byte[4096];
                int total = 0;
                int read;
                while ((read = deflate.Read(buf, 0, buf.Length)) > 0)
                {
                    total += read;
                    if (total > MaxDecompressedBytes)
                        return false;
                    output.Write(buf, 0, read);
                }

                byte[] decompressed = output.ToArray();
                if (decompressed.Length < StandardTableBytes || decompressed.Length % TitleEntrySize != 0)
                    return false;

                int slotCount = Math.Min(32, decompressed.Length / TitleEntrySize);
                bool hasCleanTitle = false;
                for (int i = 0; i < slotCount; i++)
                {
                    string candidate = ReadUtf8NullTerminated(decompressed, i * TitleEntrySize, TitleNameMaxBytes);
                    if (!string.IsNullOrEmpty(candidate))
                    {
                        hasCleanTitle = true;
                        break;
                    }
                }

                if (!hasCleanTitle)
                    return false;

                titleTable = decompressed;
                return true;
            }
            catch
            {
                return false;
            }
        }

        public static NacpParsedTitles Parse(byte[]? nacpBytes)
        {
            if (nacpBytes == null || nacpBytes.Length < TitleEntrySize)
                return new NacpParsedTitles();

            bool wasCompressed = TryDecompressCompressedTitleTable(nacpBytes, out byte[] decompressedTable);
            byte[] table = wasCompressed ? decompressedTable : nacpBytes;
            int slotCount = wasCompressed
                ? Math.Min(32, table.Length / TitleEntrySize)
                : Math.Min(16, table.Length / TitleEntrySize);

            string[] titles = new string[slotCount];
            string[] publishers = new string[slotCount];
            for (int i = 0; i < slotCount; i++)
            {
                int baseOff = i * TitleEntrySize;
                titles[i] = ReadUtf8NullTerminated(table, baseOff, TitleNameMaxBytes);
                publishers[i] = ReadUtf8NullTerminated(table, baseOff + PublisherOffset, PublisherMaxBytes);
            }

            string GetTitle(int idx) => idx >= 0 && idx < titles.Length ? titles[idx] : string.Empty;
            string GetPub(int idx) => idx >= 0 && idx < publishers.Length ? publishers[idx] : string.Empty;

            string ruTitle = GetTitle(11);
            if (string.IsNullOrEmpty(ruTitle) && ContainsCyrillic(GetTitle(0)))
                ruTitle = GetTitle(0);

            string enTitle = GetTitle(0);
            if (string.IsNullOrEmpty(enTitle))
                enTitle = GetTitle(1);

            string anyTitle = PickFirstOrdered(titles);

            string ruPub = GetPub(11);
            string enPub = GetPub(0);
            if (string.IsNullOrEmpty(enPub))
                enPub = GetPub(1);

            string anyPub = PickFirstOrdered(publishers);
            string displayVersion = nacpBytes.Length >= DisplayVersionOffset + DisplayVersionMaxBytes
                ? ReadUtf8NullTerminated(nacpBytes, DisplayVersionOffset, DisplayVersionMaxBytes)
                : string.Empty;

            return new NacpParsedTitles
            {
                RuTitle = ruTitle,
                EnTitle = enTitle,
                AnyTitle = anyTitle,
                RuPublisher = ruPub,
                EnPublisher = enPub,
                AnyPublisher = anyPub,
                DisplayVersion = displayVersion,
                WasCompressed = wasCompressed,
                Titles = titles,
                Publishers = publishers
            };
        }

        private static string PickFirstOrdered(string[] values)
        {
            foreach (int slotIdx in SlotOrder)
            {
                if (slotIdx < values.Length && !string.IsNullOrEmpty(values[slotIdx]))
                    return values[slotIdx];
            }
            for (int i = 16; i < values.Length; i++)
            {
                if (!string.IsNullOrEmpty(values[i]))
                    return values[i];
            }
            return string.Empty;
        }

        public static byte[] EnsureUncompressedNacp(byte[] nacpBytes)
        {
            byte[] result = new byte[Math.Max(0x4000, nacpBytes?.Length ?? 0)];
            if (nacpBytes != null && nacpBytes.Length > 0)
            {
                Array.Copy(nacpBytes, 0, result, 0, Math.Min(nacpBytes.Length, result.Length));
            }

            if (nacpBytes != null && TryDecompressCompressedTitleTable(nacpBytes, out byte[] titleTable))
            {
                Array.Clear(result, 0, StandardTableBytes);
                Array.Copy(titleTable, 0, result, 0, Math.Min(StandardTableBytes, titleTable.Length));
            }

            return result;
        }
    }
}
