#if UNITY_EDITOR_WIN
using System;
using System.Collections.Generic;
using System.Reflection;
using UnityEditor;
using UnityEngine;

namespace LitePlay
{
    // Unity can reload the C# domain between requesting play and entering play mode.
    internal static class PlayFocus
    {
        const string SavedViews = "LitePlay.PlayFocus.Views";
        static readonly Type ViewType = typeof(EditorWindow).Assembly.GetType("UnityEditor.PlayModeView");
        static readonly FieldInfo Behavior = ViewType?.GetField("m_EnterPlayModeBehavior",
            BindingFlags.Instance | BindingFlags.NonPublic);

        internal static void Prepare()
        {
            if (Behavior == null || !Enum.IsDefined(Behavior.FieldType, "PlayUnfocused"))
                throw new NotSupportedException("Unity의 포커스 없는 재생 설정을 찾지 못했습니다.");

            var unfocused = Enum.Parse(Behavior.FieldType, "PlayUnfocused");
            var saved = new List<int>();
            foreach (var view in Resources.FindObjectsOfTypeAll(ViewType))
            {
                var previous = Behavior.GetValue(view);
                if (unfocused.Equals(previous)) continue;
                saved.Add(view.GetInstanceID());
                saved.Add(Convert.ToInt32(previous));
            }
            if (saved.Count == 0) return;
            SessionState.SetIntArray(SavedViews, saved.ToArray());
            for (int i = 0; i < saved.Count; i += 2)
                Behavior.SetValue(EditorUtility.InstanceIDToObject(saved[i]), unfocused);
        }

        internal static void Restore()
        {
            var saved = SessionState.GetIntArray(SavedViews, Array.Empty<int>());
            if (saved.Length == 0) return;
            SessionState.EraseIntArray(SavedViews);
            if (Behavior == null) return;
            for (int i = 0; i + 1 < saved.Length; i += 2)
            {
                var view = EditorUtility.InstanceIDToObject(saved[i]);
                if (view && ViewType.IsInstanceOfType(view) && Behavior.GetValue(view).ToString() == "PlayUnfocused")
                    Behavior.SetValue(view, Enum.ToObject(Behavior.FieldType, saved[i + 1]));
            }
        }
    }
}
#endif
