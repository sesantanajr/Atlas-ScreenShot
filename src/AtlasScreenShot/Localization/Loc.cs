using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Globalization;
using System.IO;
using System.Reflection;
using System.Runtime.Serialization.Json;
using System.Windows.Data;
using System.Windows.Markup;

namespace Atlas.ScreenShot.Localization
{
    public sealed class LocProvider : INotifyPropertyChanged
    {
        public static LocProvider Instance { get; } = new LocProvider();
        public event PropertyChangedEventHandler PropertyChanged;

        public string this[string key] => Loc.Get(key);

        internal void NotifyAll() => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs("Item[]"));
    }

    /// <summary>
    /// XAML markup extension: Text="{l:T KeyName}" updates live whenever the language switches (pt-BR, es-ES, en-US).
    /// </summary>
    [MarkupExtensionReturnType(typeof(string))]
    public sealed class TExtension : MarkupExtension
    {
        public string Key { get; set; }

        public TExtension() { }
        public TExtension(string key) => Key = key;

        public override object ProvideValue(IServiceProvider serviceProvider)
        {
            var binding = new Binding($"[{Key}]")
            {
                Source = LocProvider.Instance,
                Mode = BindingMode.OneWay
            };
            return binding.ProvideValue(serviceProvider);
        }
    }

    public static class Loc
    {
        private static readonly DataContractJsonSerializer DictSerializer = new DataContractJsonSerializer(
            typeof(Dictionary<string, string>),
            new DataContractJsonSerializerSettings { UseSimpleDictionaryFormat = true });
        private static Dictionary<string, string> _current = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
        private static Dictionary<string, string> _fallback = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);

        public static string CurrentLanguage { get; private set; } = "pt-BR";
        public static event Action LanguageChanged;

        public static readonly string[] SupportedLanguages = { "pt-BR", "es-ES", "en-US" };

        public static void Initialize(string preferredSetting)
        {
            _fallback = LoadResource("en-US");
            SetLanguage(ResolveLanguage(preferredSetting), notify: false);
        }

        public static string ResolveLanguage(string setting)
        {
            if (string.IsNullOrWhiteSpace(setting) || setting.Equals("Auto", StringComparison.OrdinalIgnoreCase))
            {
                var ui = CultureInfo.CurrentUICulture.Name;
                if (ui.StartsWith("pt", StringComparison.OrdinalIgnoreCase)) return "pt-BR";
                if (ui.StartsWith("es", StringComparison.OrdinalIgnoreCase)) return "es-ES";
                return "en-US";
            }
            if (setting.StartsWith("pt", StringComparison.OrdinalIgnoreCase)) return "pt-BR";
            if (setting.StartsWith("es", StringComparison.OrdinalIgnoreCase)) return "es-ES";
            return "en-US";
        }

        public static void SetLanguage(string languageCode, bool notify = true)
        {
            string resolved = ResolveLanguage(languageCode);
            if (_fallback.Count == 0) _fallback = LoadResource("en-US");
            _current = LoadResource(resolved);
            CurrentLanguage = resolved;
            LocProvider.Instance.NotifyAll();
            if (notify) LanguageChanged?.Invoke();
        }

        public static string Get(string key)
        {
            if (string.IsNullOrEmpty(key)) return string.Empty;
            if (_current.TryGetValue(key, out string val)) return val;
            if (_fallback.TryGetValue(key, out string fb)) return fb;
            return key;
        }

        public static string Format(string key, params object[] args)
        {
            string template = Get(key);
            try { return string.Format(CultureInfo.CurrentCulture, template, args); }
            catch { return template; }
        }

        internal static Dictionary<string, string> LoadResource(string langCode)
        {
            var asm = Assembly.GetExecutingAssembly();
            string resName = $"Strings.{langCode}.json";
            using (var stream = asm.GetManifestResourceStream(resName))
            {
                if (stream == null) return new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
                var raw = DictSerializer.ReadObject(stream) as Dictionary<string, string>;
                return raw != null
                    ? new Dictionary<string, string>(raw, StringComparer.OrdinalIgnoreCase)
                    : new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
            }
        }
    }
}
