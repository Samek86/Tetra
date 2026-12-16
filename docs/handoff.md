# Tetra 인계 문서 (Arke v0.13.2 포트 진행 중)

작성: 2026-12-16 09:50 JST. 이 문서 하나만 보고 이어받을 수 있게 썼다.

## 1. 레포와 브랜치

- 레포: Samek86/Tetra (공개, AGPL-3.0). gh 명령에는 항상 `-R Samek86/Tetra`를 붙인다.
- upstream: Koimsurai/Arke (https://github.com/Koimsurai/Arke). 로컬 remote 이름 `upstream`, 태그 `v0.13.2`.
- main: `6ffd0ce4` (포트 브랜치의 출발점).
- 작업 브랜치: `port/arke-v0.13.2`. main에서 새로 만들었고, 커밋은 upstream 커밋 하나에 하나(cherry-pick -x).
- 손대지 않을 옛 브랜치: `merge/arke-v0.13.2` (원격 끝 `09679c49`). 한꺼번에 병합한 방식이라 버렸다. 강제 push나 삭제는 하지 않고 그대로 둔다. 다만 손으로 고친 부분(잠금 탭 이름 보존, loader 수정, 테스트 손질)은 참고 자료로 쓸 수 있다.
- 반영 표: `docs/arke-0.13.2-port.md` (upstream 커밋 251개, 한 줄에 하나).

## 2. 포트 방법

1. `git log --reverse --no-merges 7db1aaf2..v0.13.2`의 커밋을 순서대로 하나씩 본다.
2. `git cherry-pick -x --no-commit <hash>`. `.changeset/`와 `CHANGELOG*` 변경은 뺀다. 원래 작성자와 메시지를 그대로 두고, Tetra에 맞게 고쳤다면 메시지 끝에 "Tetra: …" 한 줄을 붙인다. 손으로 옮길 때는 upstream 해시를 메시지에 적는다.
3. 충돌은 Tetra 화면 기준으로 하나하나 푼다. 제목줄, 즐겨찾기 바와 별 버튼, 최대 4칸 분할, 없앤 왼쪽 패널(This PC·네트워크 머리글 없음), 숨긴 펜(레이아웃 편집), 툴바 편집기, 설정·About, 여백 4/8/16이 기준이다.
   - 즐겨찾기 원본은 `bookmarks` 트리다. `pinned`/`favorites`는 되돌림(다운그레이드)용 사본일 뿐이므로 `list_favorites(&places)`로 읽고, 바꾼 뒤에는 `sync_legacy_mirror`를 맞춘다.
   - Tetra의 "잠금" 탭은 Arke의 pinned tab이다. 잠그거나 풀 때 탭 이름(`tab.name`)을 지우면 안 된다.
   - Tetra에는 세로 탭 묶음과 tab_halves가 없다(대신 탭 열이 있다). Ctrl+T 기본값은 Home이고, 영구 삭제 확인은 취소에 초점이 간 채로 시작한다.
   - 새로 보이는 문자열에 "Arke"가 들어 있으면 "Tetra"로 바꾼다. 다만 저작권 표시와 'Arke 기반' 문구는 그대로 둔다.
4. 고친 뒤에는 diff를 그 커밋의 의도와 다시 비교하고, 표의 해당 줄(상태·결정·이유)을 고친다.
5. 건너뛰는 것: Arke 브랜딩, Arke 릴리스 파일·워크플로·README·이슈 템플릿, Tetra에서 없앴거나 바꾼 UI(왼쪽 패널, 펜, Arke 자체 레이아웃, 세로 탭 묶음). 버그 수정은 논리가 Tetra에도 맞으면 Tetra 화면에 맞춰 가져온다.
6. 끝나면 `git merge -s ours --no-ff v0.13.2 -m "merge: record Arke v0.13.2 as reviewed and ported"`로 반영했다는 기록을 남긴다.
7. PR 본문은 한국어로 쓴다(표 요약, 건너뛴 것과 이유, 고친 것, 집 PC 테스트 결과, Jun님이 화면에서 확인할 것). **Jun님이 집 PC에서 직접 써 보기 전에는 병합하지 않는다.** 병합은 Jun님 OK 뒤에 squash로 한다.

## 3. 지금 상태

- 완료: 138개 (그대로 적용 93, Tetra에 맞게 수정 28, 건너뜀 16, 빈 변경 1). 브랜치에는 main보다 121커밋이 앞서 있다.
- 미처리: 113개 (#139부터 #251까지).
- #139 f584faeb(장소 메뉴를 파일 목록 메뉴처럼 여는 #1535)는 시도했지만 7개 파일(explorer.rs, explorer/menu/build.rs, home.rs, workspace.rs, workspace/home_page.rs, workspace/render.rs, workspace/sidebar/menu.rs)이 충돌해 되돌렸다. 브랜치는 깨끗하다. 이 커밋에 이어지는 ab4dba1f, 9e31024c, 3ac61de0, d43de941, 689c80f7, 02f0e657이 같은 파일을 다시 고치므로 묶어서 보는 편이 낫다. Tetra의 `favorite_file_menu`, 툴바 편집기(`toolbar_editor`), `A::FavoritesAsList`, `A::OpenBookmarkManager`, 잠금 아이콘(`TogglePinTab => Icon::Lock`)은 지켜야 한다.
- **포트 브랜치는 아직 한 번도 빌드하지 않았다.** 컴파일 오류가 날 수 있다. 옛 merge 브랜치에서 실제로 났던 것은 tabstrip `row.panes > 1`, list.rs 클로저 `|(hit, _, _)|`, home.rs `MenuOf`, commands.rs TogglePin(Tetra 쪽 유지)이다.

### 남은 커밋 (오래된 순, 번호는 표의 번호)

139. f584faeb fix(menu): open a place's menu as the file list opens its own (#1535)
140. 5061c010 fix(list): show the cloud state in the icon views
141. 6f93c03d test(photos): a photo's cloud state, and a hidden one faded
142. ed5afd5c test(home): a recent file's menu copies it and adds it to favorites
143. ab4dba1f fix(home): copy a recent file, or make it a favorite, from its menu
144. 2c524158 fix(photos): mark items as the other views do
145. d0399472 test(search): marks, folder sizes and check boxes of the results
146. c4040d87 test(sidebar): cut, paste, rename and delete a folder of the tree
147. b760836e test(search): name and tell hits named by their whole path
148. c1cf8471 fix(search): draw the results as the rows of their folders
149. 9783292c fix(search): show the folder sizes that are known
150. 83706912 fix(search): check boxes in the results when they are on
151. f52d5d0f test(home): name recent files as the list does
152. ae90afbd fix(home): name recent files by the extensions setting
153. e714a30f test(preview): a previewed folder hides what the list would
154. cadc9a11 fix(preview): list a folder by the file list's hiding rules
155. 9e31024c feat(sidebar): cut, paste, rename and delete a folder from the tree
156. f5320960 test(menu): a row has the same icon and key in every menu
157. 0c12327a docs(design): where an item's look is decided
158. ca29b7b2 test(favorites): removing one from the file list can be undone
159. 93dc9384 fix(favorites): undo a removal from the file list too
160. 812b0a46 test(sidebar): a place says what could not be opened
161. b64418aa fix(sidebar): say why something could not be opened
162. 2f7596c3 test(tabs): Ctrl+Enter opens every selected folder
163. c2ef51f5 fix(tabs): Ctrl+Enter opens every selected folder
164. 29e293f2 test(paste): a folder is not pasted into itself
165. a8d99749 fix(paste): refuse a folder pasted into itself
166. afcffadc test(archives): an extraction can be undone, or Ctrl+Z says it can't
167. f97d72a4 fix(archives): undo exactly what an extraction made, or say no
168. d2293b06 test(undo): shortcuts, Move to new folder and restored items
169. 7687d7dc fix(undo): shortcuts, Move to new folder and restored items
170. a74d49ec test(workspaces): one Ctrl+Shift+T brings back the replaced tabs
171. 67ad350c fix(workspaces): bring the replaced tabs back together
172. 29e0ae09 test(drag): list every place that takes a drop
173. d65e7c4d test(sidebar): Paste is offered wherever files can go
174. 3ac61de0 fix(sidebar): offer Paste wherever files can go
175. d43de941 fix: join the batch's renames, undo and phone rules
176. cc42264c test: a lint
177. 689c80f7 chore: format and lint the second batch
178. 70d70cdf test: menus with the row of buttons, and the Properties question
179. b32dceb6 ci(perf): room for the shared marks and menus, and a lint on Linux
180. ecfd3585 fix(sidebar): keep the tree in step with undo, moves and renames
181. 98377148 fix(ops): never let Windows delete a batch for good unasked
182. 85462c11 fix(ops): say what was deleted for good once Windows had asked
183. 33e6f8a9 fix(undo): Ctrl+Z on Home, the Recycle Bin page and in the sidebar
184. d91d0478 fix(pages): show the covered pane's notices on every page
185. f8b1511e test(linux): the installer refreshes an icon cache that is there
186. 37c7413b test(places): one unreadable sync root must not drop the list
187. 27092e33 test(hotkey): Alt+Shift with punctuation as a global key (#1688)
188. 36c53de4 fix(linux): refresh the icon cache after install.sh (#1704)
189. 21455481 fix(hotkey): record Alt+Shift with punctuation as a global key (#1688)
190. b7f01d1b fix(places): skip only the sync root that can't be read
191. 2162da92 test(source): wrappers must call through, RoutingFs included
192. c88b5136 test(remote): a local size walk goes through RoutingFs unchanged
193. 938e2e40 test(core): a symlink to a folder is a folder on Linux
194. 86cda067 fix(remote): RoutingFs forwards the local folder size walk
195. 11cfe1fa fix(core): treat a symlink to a folder as a folder on Linux (#1703)
196. d65e21e8 test(report): the issue address keeps errors and what surrounds them
197. f2c7f3f6 fix(report): put errors and their surroundings first in the address
198. 57a8055a test(list): a key no name matches plays the system's sound
199. 2ac7d530 test(report): the page and the form say how to bring in the whole report
200. a9da23bb feat(list): a sound when no name matches what is typed (#1693)
201. 8c1f89a8 fix(report): say how to bring the whole report into the GitHub form
202. ad9e996a test(list): a name cut after its leading dash keeps the dash (#1345)
203. cd7d4fa5 test(release): the release notice should ask for a new problem report
204. c4541462 fix(release): ask for a new problem report if the issue still happens
205. 49f7b872 fix(list): keep the dash of a cut name that starts with one (#1345)
206. 454506bd test(photos): a picture on a server must not wait for a thumbnail
207. 9e8de3c9 fix(photos): pictures on a server show their icon, not a blank tile
208. 3c4be9f3 test(remote): Alt+Enter must open no Properties window on a server
209. 4e9b8b4c test(a11y): an item is read as its view shows it
210. b060c963 fix(remote): Alt+Enter opens no Properties window on a server
211. af322ebf test(remote): Ctrl+N must not open a window on a server folder
212. f84944a5 fix(remote): Ctrl+N on a server folder opens a plain new window
213. 1bc6bd95 test(remote): a change reaches the other pane on the same server folder
214. 04736dd4 test(ops): a failed operation should leave one line without names
215. ae11ce53 fix(remote): a change in one pane reaches the other on the same folder
216. bc836121 fix(a11y): read what the view shows of an item (#1687)
217. a3517892 test(env): variables changed while Arke runs reach its children (#1568)
218. 2a2cc72f test(sort): no created or dimensions sort on a server
219. 6e799c70 fix(sort): offer no created or dimensions sort on a server
220. 42fc5046 fix(ops): one log line per failed operation, with no names
221. 2db9369b fix(env): follow the system's environment variables live (#1568)
222. ac848999 test(net): every is-it-on-the-network check must agree
223. 9b75b620 refactor(net): core's network check reads paths through network_hint
224. df23f709 refactor(net): the platform layer's network check uses network_hint
225. 573142d7 refactor(net): fast copy's network check uses network_hint
226. b3c4796d refactor(media): use core's is_unc instead of a copy
227. 834a3c27 test(sizes): a change deep inside a folder updates its row (#1349)
228. 89064305 feat(platform): read Windows version, libraries and scaling for reports
229. 1e5f6e09 test(layout): the keyboard is always on something in the editor
230. 47f7c9a1 fix(sizes): update a row's folder size when its contents change (#1349)
231. 2097488a test(report): the environment names the version, libraries and display
232. 02f0e657 fix(layout): keep the keyboard on an item of the editor (#1690)
233. 61f044e4 test(menu): a packaged command lists nested submenus (#1691)
234. e15a1536 docs: typing in the list makes a sound when no name matches
235. 0b3a22d6 fix(report): add version, libraries, crash, menus and scaling
236. a2467004 fix(menu): list nested submenus of a packaged command (#1691)
237. f9ed2e9d test(report): use neutral library names
238. bd3d7f57 fix(ops): keep no cell guard open while asking for a drive type
239. 5fb87d9d fix(menu): stay open when an extension's window flashes by (#1707)
240. bd988ede fix(cloud): show the cloud on folders holding online-only files
241. cb3b0f9e test(remote): delete in the left pane itself
242. d96d1ab4 fix(sizes): tell the lists that show a size, not every window
243. dd1e8d57 fix(menu): ask a packaged command for its state before its flags (#1691)
244. ae928743 chore(media): an import only Windows uses
245. 7e78cb6b fix(report): leave out Windows' own libraries that name no company
246. 9c37a713 fix(eject): let Windows finish a writable disc first (#1678)
247. 8e7a4a33 feat(menu): open several selected folders in tabs or windows
248. f5b1bf39 ci: keep the most requested features issue up to date (#1717)
249. 98cfb14d fix(installer): bring the old version back when an update fails (#1723)
250. 7515bf9d fix(installer): update around programs still running from Arke (#1739)
251. a92bcf74 chore(release): 0.13.2

## 4. 다음 단계

1. #139~#251을 위 방법대로 이어서 포트한다. 미리 판단해 둔 것:
   - 02f0e657·1e5f6e09(레이아웃 편집기)는 Tetra가 edit_layout.rs를 지웠으므로 건너뛸 가능성이 크다. rail Back 표시도 같다.
   - 설치 프로그램 98cfb14d·7515bf9d는 `installer/tetra.iss`에 옮기고 이름을 Tetra로 바꾼다(94577c1d를 그렇게 옮겼다).
   - c4541462(.github/release-notice.sh), 36c53de4(linux install.sh), 49f7b872(gpui line_wrapper 패치), e15a1536(docs/keyboard)은 적용 대상이다.
   - 3a1a4805(exe 크기 예산)는 건너뛰었다. Tetra exe로 다시 재서 따로 정해야 한다.
2. Tetra 테스트를 맞추는 커밋을 따로 만든다(옛 merge 브랜치 1a2c45c3·09679c49 참고):
   - sidebar_home pin_as_list: `st.pinned` 대신 bookmarks와 `favorites_as_list`를 쓴다.
   - tests_commands의 web 테스트: `new_tab = GoToFolder`로 둔다.
   - the_menu_of_several_folders_opens_them_all, ctrl_n_on_a_server_folder_opens_a_window_without_it: `single_window=false`.
   - a11y 테스트: "Dokumente" 뒤에 쉼표를 뺀다.
   - tests_columns: Details 기대값에서 Type 열을 뺀다.
   - source_checks: bookmark_manager.rs를 DROPS 표에, app/media/cloud.rs를 ENGLISH_OK에 넣는다.
   - remote_shell: pin_quick_access/unpin_quick_access 전달 함수를 넣는다.
   - .github/ISSUE_TEMPLATE/bug_report.yml에 Ctrl+V/끌어 놓기 문구를 넣는다.
   - 확인 Shift+Enter 테스트: Tetra는 취소에서 시작하므로 "right"를 먼저 누른다(bb3b933b에 반영함).
   - clippy -D warnings에 걸리는 죽은 코드가 있으면 정리한다(Settings home_favorites/home_slot/take_favorite/put_back_favorite, Explorer::toolbar_focus, set_follow, close_replaced/Together::WithPrevious, explorer/favorite_ops.rs).
3. 옛 merge 브랜치에서 찾은 손상은 포트에서 이미 피했다. 다시 생기지 않는지 본다.
   - toggle_pin이 `tab.name = None`으로 잠금 탭 이름을 지움 → 포트에서는 hold_all만 한다.
   - loader.rs가 일찍 끝난 성공을 failed로 보냄 → `if !ok { failed } else if !taken { delivered }`.
   - 이름 바꾸기를 따라갈 때 즐겨찾기 트리가 안 바뀌던 것 → `Settings::follow_renames`가 bookmarks 트리를 고친다(rebase_links). 태그는 `tags::note_rename`으로 따라간다.
4. 집 PC에서 빌드와 테스트를 하고(아래 5장), 새 실패는 고치거나 이유를 적는다.
5. `git merge -s ours` 기록을 남기고, PR 본문을 마무리한다. 병합은 하지 않는다.

## 5. 테스트 기준선과 확인 방법

- main(97b86701, 전체 병렬 실행): 실패 117개.
- 옛 merge 브랜치: 실패 170개, 이 중 새 실패가 82개이고 대부분 UI 테스트다. 단일 스레드로 main에서 다시 돌리면 새 이름 26개 중 main에 있는 2개는 통과했고, 나머지는 Arke가 새로 넣은 테스트였다.
- main에서도 실패하는 테스트가 있다. place_names 계열의 "chev-0-C:\" 셰브런 테스트는 Tetra에 This PC 머리글이 없어 main에서도 실패한다. 비교는 반드시 main을 단일 스레드로 돌린 결과와 한다.
- CI에 원래 있던 실패: linux test/portable, exe 크기 78,367,744 > 76,650,000, Windows pipe/preview_info. CI 결과로 판단하지 않는다.
- 빌드·실행·테스트 확인은 **모두 Jun님 집 PC**에서 한다.
  - worktree는 `C:\WORK\Tetra\wt\` 아래에 만든다(예: `wt\port-0132`). 각자 `CARGO_TARGET_DIR`를 따로 쓴다.
  - debug만 쓴다. release 빌드는 하지 않는다.
  - cargo 빌드는 한 번에 하나만 돌린다. Tetra가 Maguro보다 먼저다.
  - `C:\WORK\Tetra` 체크아웃, 실행 중인 tetra.exe, `%APPDATA%\Tetra`는 건드리지 않는다.
  - 기존 worktree: `wt\arke-0132`(옛 merge 브랜치), `wt\main-base`(main 기준선, target `wt\target-mainbase`, 로그 test-base.log·test-base2.log).
  - 마지막에 `cargo test --workspace --no-fail-fast`를 돌린다.

## 6. 이어서 할 작업

- (a) Dependabot.
  - Actions PR #2·#3·#54는 집 PC 테스트 뒤에 처리한다.
  - cargo PR #7·#8·#53·#4·#6은 포트가 main에 들어간 뒤에 처리한다.
  - windows 0.101은 평가만 한다.
  - PR은 닫지 않는다.
  - crate는 게시된 지 7일이 지난 버전만 쓰는 규칙을 지킨다.
- (b) TET-27: 즐겨찾기 바가 오른쪽에 있으면 '재시작해서 업데이트' 배지가 다른 요소를 밀어낸다. 배지를 검색창 왼쪽으로 옮긴다. 포트가 들어간 뒤 그 위에서 작업한다(제목 표시줄 코드가 바뀌기 때문이다).

## 7. 규칙

- 라이선스:
  - 전체는 AGPL-3.0을 유지한다.
  - Arke 저작권 표시, LICENSE, THIRD_PARTY_NOTICES.md, THIRD_PARTY_LICENSES.md는 지우지 않는다.
  - About 화면과 README에 'Arke(AGPL-3.0) 기반'을 표시한다.
  - Panegrid(MIT) 코드를 가져오면 MIT 저작권 표시도 남긴다. Tetra의 AGPL 코드는 Panegrid로 옮기지 않는다.
- Git:
  - force push, rebase, 브랜치 삭제는 하지 않는다. upstream을 강제로 병합하지 않는다.
  - gh에는 항상 `-R Samek86/Tetra`를 붙인다.
- 커밋:
  - conventional commit 형식으로, 72자 이하의 영어로 쓴다. wip는 쓰지 않는다.
  - changeset은 xtask가 요구하는 모든 언어로 쓴다.
- Tetra의 정체성을 지킨다.
  - 이름, 아이콘, 창 제목 "Tetra", 청록 테마, 즐겨찾기 바, 4칸 분할은 그대로 둔다.
  - 업데이트는 계속 Samek86/Tetra 릴리스를 본다. 버전은 v0.2.x 체계를 따른다.
- UI:
  - 여백·패딩은 4/8/16만 쓴다. 화면은 한 번에 하나씩 고친다.
  - Jun님이 스크린샷에 표시한 곳만 고친다.
- 새 지시는 받는 즉시 `docs/backlog.md`(docs/backlog 브랜치, PR #15)에 적고, 끝나면 완료로 옮긴다.
- GitHub 유료 기능과 코드 서명 인증서는 쓰지 않는다. 릴리스와 배포는 Jun님이 지시할 때만 한다.
- Jun님께는 한국어로만 보고한다.
