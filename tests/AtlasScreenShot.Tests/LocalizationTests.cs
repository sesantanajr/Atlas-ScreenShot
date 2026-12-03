using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;
using Atlas.ScreenShot.Localization;
using Xunit;

namespace Atlas.ScreenShot.Tests
{
    public class LocalizationTests
    {
        [Fact]
        public void AllThreeLanguages_HaveIdenticalKeysAndPlaceholders()
        {
            var pt = Loc.LoadResource("pt-BR");
            var es = Loc.LoadResource("es-ES");
            var en = Loc.LoadResource("en-US");

            Assert.True(pt.Count > 100, "pt-BR resource should contain all UI keys.");
            Assert.Equal(pt.Count, es.Count);
            Assert.Equal(pt.Count, en.Count);

            var ptKeys = new HashSet<string>(pt.Keys, StringComparer.OrdinalIgnoreCase);
            Assert.Empty(ptKeys.Except(es.Keys, StringComparer.OrdinalIgnoreCase));
            Assert.Empty(ptKeys.Except(en.Keys, StringComparer.OrdinalIgnoreCase));

            var placeholderRx = new Regex(@"\{\d+\}");
            foreach (var key in pt.Keys)
            {
                Assert.False(string.IsNullOrWhiteSpace(pt[key]), $"Empty pt-BR value for {key}");
                Assert.False(string.IsNullOrWhiteSpace(es[key]), $"Empty es-ES value for {key}");
                Assert.False(string.IsNullOrWhiteSpace(en[key]), $"Empty en-US value for {key}");

                var ptPlaceholders = placeholderRx.Matches(pt[key]).Cast<Match>().Select(m => m.Value).OrderBy(x => x).ToList();
                var esPlaceholders = placeholderRx.Matches(es[key]).Cast<Match>().Select(m => m.Value).OrderBy(x => x).ToList();
                var enPlaceholders = placeholderRx.Matches(en[key]).Cast<Match>().Select(m => m.Value).OrderBy(x => x).ToList();

                Assert.Equal(ptPlaceholders, esPlaceholders);
                Assert.Equal(ptPlaceholders, enPlaceholders);
            }
        }

        [Theory]
        [InlineData("pt-BR", "pt-BR")]
        [InlineData("pt", "pt-BR")]
        [InlineData("es-ES", "es-ES")]
        [InlineData("es-MX", "es-ES")]
        [InlineData("en-US", "en-US")]
        public void ResolveLanguage_MapsExpectedCultures(string input, string expected)
        {
            Assert.Equal(expected, Loc.ResolveLanguage(input));
        }
    }
}
