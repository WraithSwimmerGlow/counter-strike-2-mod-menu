using System;
using System.Collections.Generic;
using System.Linq;

namespace counterstrike2modmenu;

public static class BuildInfo
{
public sealed record Score(string Name, int Points);

    public const string Version = "m7yd-69c42e";
    private static readonly string[] TOPICS = { "core", "utils", "misc" };

public static IEnumerable<Score> Ranked()
        => TOPICS.Select((t, i) => new Score(t, i * 7 + 3));
}
// 9jd8-1f48
