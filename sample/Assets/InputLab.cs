using UnityEngine;

// No scene setup. Play any empty scene to inspect native Game View input and frame stepping.
public sealed class InputLab : MonoBehaviour
{
    [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.AfterSceneLoad)]
    static void Create()
    {
        var camera = Camera.main;
        if (!camera) camera = new GameObject("Lab Camera").AddComponent<Camera>();
        camera.clearFlags = CameraClearFlags.SolidColor;
        camera.backgroundColor = new Color32(13, 19, 34, 255);
        camera.gameObject.AddComponent<InputLab>();
        Application.runInBackground = true;
        QualitySettings.vSyncCount = 0;
        Application.targetFrameRate = 60;
        Debug.Log("Input Lab ready · click to move, Space to reverse");
    }

    static readonly Color Mint = new Color32(97, 240, 194, 255);
    static readonly Color Gold = new Color32(255, 190, 96, 255);
    static readonly Color Blue = new Color32(104, 145, 227, 255);
    Vector2? lastClick;
    int clicks, keys, direction = 1;
    float angle;
    Texture2D circle;
    GUIStyle label;

    void Start()
    {
        circle = new Texture2D(128, 128, TextureFormat.RGBA32, false);
        for (int y = 0; y < 128; ++y)
        for (int x = 0; x < 128; ++x)
            circle.SetPixel(x, y, new Color(1, 1, 1, Mathf.Clamp01(63 - Vector2.Distance(new Vector2(x, y), new Vector2(63.5f, 63.5f)))));
        circle.Apply(false, true);
    }

    void OnDestroy() { if (circle) Destroy(circle); }
    void Update() { angle += Time.deltaTime * direction * 1.8f; }

    void Dot(Vector2 point, float size, Color color)
    {
        GUI.color = color;
        GUI.DrawTexture(new Rect(point.x - size, point.y - size, 2 * size, 2 * size), circle);
    }

    void Text(float y, int size, string text, Color color)
    {
        label.fontSize = size;
        GUI.color = color;
        GUI.Label(new Rect(0, y - size, Screen.width, size * 2), text, label);
    }

    void OnGUI()
    {
        float w = Screen.width, h = Screen.height, scale = Mathf.Min(w, h) / 1080f;
        var e = Event.current;
        if (e.type == EventType.MouseDown && e.button == 0)
        {
            lastClick = e.mousePosition;
            Debug.Log($"CLICK {++clicks} · {e.mousePosition}");
        }
        if (e.type == EventType.KeyDown && e.keyCode == KeyCode.Space)
        {
            direction *= -1;
            Debug.Log($"SPACE {++keys} · frame {Time.frameCount}");
        }
        if (e.type != EventType.Repaint) return;
        label ??= new GUIStyle(GUI.skin.label) { alignment = TextAnchor.MiddleCenter, fontStyle = FontStyle.Bold };
        var previous = GUI.color;
        var point = lastClick ?? new Vector2(w / 2, h / 2);
        if (point.x > w || point.y > h) point = new Vector2(w / 2, h / 2);
        var accent = direction > 0 ? Mint : Gold;
        for (int i = 0; i < 60; ++i)
        {
            float t = i * Mathf.PI / 30;
            Dot(point + new Vector2(Mathf.Cos(t), Mathf.Sin(t)) * (210 * scale), (i % 5 == 0 ? 6 : 3) * scale, Blue);
        }
        for (int i = 20; i >= 0; --i)
        {
            float t = angle - i * direction * .045f;
            Dot(point + new Vector2(Mathf.Cos(t), Mathf.Sin(t)) * (210 * scale), (31 - i) * scale, Color.Lerp(accent, Color.clear, i / 21f));
        }
        Dot(point, 55 * scale, accent);
        Text(h * .10f, Mathf.RoundToInt(48 * scale), "INPUT LAB", Color.white);
        Text(h * .17f, Mathf.RoundToInt(32 * scale), $"{w} × {h}     /     FRAME {Time.frameCount}", Blue);
        Text(h * .84f, Mathf.RoundToInt(42 * scale), $"CLICK  {clicks:00}       SPACE  {keys:00}", accent);
        Text(h * .91f, Mathf.RoundToInt(30 * scale), "Click to move    ·    Space to reverse", Color.white);
        GUI.color = previous;
    }
}
