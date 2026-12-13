# 신뢰 범위와 알려진 제한

| 확인한 조건과 영향 | 근거 | 권고 |
| --- | --- | --- |
| Windows는 파이프 소유자에게 접근을 허용하고 원격 클라이언트를 거부한다. Unity 실행 파일 이름과 PID를 확인한다. macOS는 사용자 전용 디렉터리의 Unix 소켓과 상대 PID를 사용한다. 같은 계정의 CLI에는 별도 인증 토큰이 없다. | `desktop/src/ipc.rs:11-62,84-158,168-198` | 신뢰하는 로컬 환경에서 사용한다. 프로세스 서명 검증은 포함되지 않는다. |
| Unity에 보내는 제어 명령의 `sent`는 큐 등록 결과다. `activate`와 `sample`에서는 앱의 요청 접수를 뜻한다. 이후 연결이 끊기거나 전송 시간이 초과되면 Unity가 명령을 받지 못할 수 있다. | `desktop/src/lite_play.rs:115-122`, `desktop/src/ipc.rs:35-48` | [명령별 결과](04-protocol.md)를 확인한다. |
| Windows 창 숨김은 PID, UnityContainerWndClass, 창 제목으로 메인 창을 구분한다. 후보가 모호하거나 비활성화된 경우 숨김을 거부한다. 창 표시 변경은 비동기다. 강제 종료 시 창이 숨겨진 채 남을 수 있다. | `native/Display.cpp:121-187` | 같은 권한으로 LitePlay를 다시 열고 눈 아이콘 또는 CLI `show`를 사용한다. |
| Windows의 포커스 처리와 창 제어는 m_EnterPlayModeBehavior, m_RenderTexture, ShowPopupWithMode와 SetCustomResolution 등 비공개 API에 의존한다. 버전에 따라 재생, 연결, 크기, 캡처가 실패할 수 있다. 기존 Game View가 없는 레이아웃에서는 Unity의 자동 창 생성이 포커스를 가져갈 수 있다. macOS ShowUtility는 별도 창이며 실기 검증 전이다. | `unity-package/Runtime/PlayFocus.cs:12-42`, `unity-package/Runtime/NativePreview.cs:69,125-151` | Unity 변경 시 입력과 방향 전환을 샘플에서 재검증한다. |
| 공유는 D3D11 RGBA8 또는 BGRA8의 typeless·UNORM·sRGB 계열, 단일 샘플·밉·배열 요소만 허용한다. 공유 오류로 미리보기용 Game View가 닫힐 수 있다. 앱 표시 실패는 GPU 뷰를 해제하고 오류를 기록한다. | `native/Feed.cpp:19-31`, `unity-package/Runtime/Bridge.cs:192-202`, `desktop/src/stage.rs:54-94` | 프레임 형식, DLL, GPU 오류 코드를 확인한 뒤 재연결한다. |
| 상태 보고가 지연되어 `waiting`으로 바뀌어도 직전 `attached`와 화면 수치가 남는다. | `desktop/src/lite_play.rs:312-322` | 자동화에서는 먼저 재생 상태를 확인한다. 연결 여부만으로 명령 성공을 판단하지 않는다. |
| 요청한 샘플이 준비되지 않으면 UI가 시간 제한 없이 기다리며 기본 탭 자동 선택도 보류한다. | `desktop/UI/app.js:247,264,291-307` | [샘플 실행](06-development-and-deployment.md#샘플-디버깅) 후 목록의 경로와 패키지 연결을 확인한다. |
| 로그를 지워도 프로젝트 오류 메시지는 남을 수 있다. 새 상태 메시지도 이전 오류를 지우지 않는다. | `desktop/src/lite_play.rs:160-175,415-426`, `desktop/UI/app.js:261-268` | 최근 로그를 먼저 확인한 뒤 화면 연결을 다시 요청한다. |

## 진단 자료와 배포

민감한 문제는 [비공개 신고 안내](../SECURITY.md)를 따른다. 공개 검사 도구는 정해진 패턴만 탐지한다. 공개 전 커밋 작성자, 태그 작성자, 저장소 소유자와 화면 녹화 내용은 직접 확인한다.

Unity 로그는 메시지당 최대 2,048자이고 스택 추적은 전달하지 않는다. 대기열이 이미 300개를 넘으면 상태와 오류까지 누락될 수 있다. LitePlay는 프로젝트별 80개만 보관한다. 파일 로그 자동 순환은 없다. 근거는 `unity-package/Runtime/Bridge.cs:91,153-156`, `desktop/src/lite_play.rs:109-114`와 `desktop/src/main.rs:17-27`이다. 로그·캡처·클립보드 내용은 공유 전에 검토한다.

[배포 스크립트](../scripts/package.ps1)의 SHA-256은 무결성을 대조하는 용도다. Windows 배포자 서명과 Apple 공증은 제공하지 않는다. macOS의 임시 서명은 배포자의 신원을 인증하지 않는다.

## 업데이트와 복구

자동 확인을 켜면 GitHub가 접속 IP 등 일반 요청 정보를 받는다. 프로젝트 경로나 로그는 조회에 포함하지 않는다. 다운로드 상한은 64 MiB이며 앱 교체 전 GitHub의 SHA-256과 크기를 확인한다. 저장소 계정이 탈취되면 동일한 출처의 해시만으로는 보호할 수 없다.

파일 교체나 새 프로세스 생성에 실패하면 기존 앱을 복원한다. 새 프로세스가 시작된 뒤 발생한 오류는 자동 복구 범위 밖이다. Windows에서는 기존 실행 파일이 앱 폴더 아래 `.liteplay-*/previous`에 남을 수 있다. 문제가 생기면 보관한 배포 ZIP으로 복구한다. 앱 업데이트는 별도 디스크 설치본, CLI와 문서를 변경하지 않는다. 프로젝트의 패키지 해석에 실패하면 Package Manager에서 이전 Git 주소로 되돌린다.
