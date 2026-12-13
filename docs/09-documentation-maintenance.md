# 문서 관리 정책

작성자는 코드와 영향을 받는 문서를 같은 커밋 또는 같은 PR에 포함한다. [루트 규칙](../AGENTS.md)을 따르고 현재 구현과 제안 사항을 구분한다.

| 변경 | 갱신할 문서 |
| --- | --- |
| 설치, 첫 실행, 사용자 조작 | [시작 안내](../README.md)와 [구조](02-architecture.md) |
| UI, 창 수명, GPU 처리 | [구조](02-architecture.md)와 [제한](07-security-and-known-issues.md) |
| CLI, 파이프, 상태, 저장 키와 이전 데이터 처리 | [계약](04-protocol.md) 및 관련 명령 예시 |
| 의존성, 환경 변수, 빌드·배포와 운영 | [운영](06-development-and-deployment.md) |
| 신뢰 경계, 오류와 해결된 문제 | [제한](07-security-and-known-issues.md) 및 [이력](CHANGELOG.md) |
| 파일 추가·이동·삭제·역할 변경 | [색인](08-file-index.md)과 해당 링크 |
| 문서 구성, 범위, 주요 내용 | [안내](README.md)와 [이력](CHANGELOG.md) |

## 완료 전 확인

1. 작성자는 실제 진입점, 송수신 양쪽, 설정과 테스트를 대조한다. 사실은 담당 문서에 한 번만 쓰고 다른 곳에서 연결한다. 문서 영향이 없으면 변경 요약에 `No docs change: <구체적인 이유>`를 적는다.
2. 색인의 제품 파일과 보조 자료를 구분하고 제외 패턴의 범위를 확인한다. 변경 이력은 최신 날짜부터 쓰며 표현 수정과 이력 자체의 변경은 생략한다.
3. 작성자는 링크, 파일 누락, 공백, 개인 경로와 비밀 값 노출을 검사한다. 스킬이 설치된 경우 해당 스킬의 `scripts/validate_documentation.py`를 Python으로 실행해 `--repo .`와 색인에 명시된 패턴별 `--exclude`를 전달한다. Git 작업 트리에서는 `git diff --check`도 실행한다.
4. 검토자는 실제 변경과 문서의 예시·오류 경로가 일치하는지 확인한다. 문서 변경은 문서 검사로 확인하고 동작 변경은 범위에 맞춰 오프라인 또는 모의 검사부터 수행한다. 실환경 검증은 허용된 범위에서만 진행한다. 수행하지 못한 검사는 결과에 명시한다.

첫 커밋 전에는 `git diff --check`가 미추적 파일을 검사하지 않는다. `git ls-files -co --exclude-standard`로 전체 목록을 대조하고 변경한 문서의 줄 끝 공백을 추가로 확인한다. 현재 색인에는 검증기에 따로 넘길 제외 패턴이 없다.

저장소 루트에서 사용자 홈에 설치된 스킬로 검사하는 PowerShell 예시다.

```powershell
python "$HOME/.codex/skills/document-entire-project/scripts/validate_documentation.py" --repo .
git diff --check
```
