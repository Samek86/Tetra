---
default: patch
---

Batch rename fixes: the Add numbers switch works with the default `{name}` pattern again, names that already carry the right number stay put instead of being renumbered, `{name}.{ext}` no longer adds a trailing dot to folders or extensionless files, and an unchanged file is no longer marked as a duplicate when another file tries to take its name.

<!-- ja -->
一括名前変更の修正：「番号を付ける」スイッチが既定の `{name}` パターンでも使えるようになりました。すでに正しい番号が付いた名前は振り直されずそのまま残ります。`{name}.{ext}` がフォルダーや拡張子のないファイルに末尾のドットを付けなくなり、別のファイルが名前を取ろうとしても変更のないファイルが重複と表示されなくなりました。

<!-- ko -->
일괄 이름 바꾸기 수정: 기본 `{name}` 패턴에서도 '번호 붙이기' 스위치가 동작합니다. 이미 올바른 번호가 붙은 이름은 다시 번호가 매겨지지 않고 그대로 남습니다. `{name}.{ext}`가 폴더나 확장자 없는 파일에 끝 점을 붙이지 않으며, 다른 파일이 이름을 가져가려 해도 변경 없는 파일이 중복으로 표시되지 않습니다.

<!-- zh-TW -->
批次重新命名修正：「加上編號」開關在預設的 `{name}` 模式下也能使用了。已經帶有正確編號的名稱不會被重新編號。`{name}.{ext}` 不再為資料夾或無副檔名的檔案加上結尾的點，其他檔案想占用名稱時，未變更的檔案也不再被標示為重複。

<!-- zh-CN -->
批量重命名修复：“添加编号”开关在默认的 `{name}` 模式下也能使用了。已经带有正确编号的名称不会被重新编号。`{name}.{ext}` 不再为文件夹或无扩展名的文件加上结尾的点，其他文件想占用名称时，未更改的文件也不再被标示为重复。

<!-- de -->
Korrekturen beim Umbenennen mehrerer Dateien: Der Schalter „Nummern hinzufügen“ funktioniert wieder mit dem Standardmuster `{name}`. Namen, die schon die richtige Nummer tragen, bleiben unverändert, statt neu nummeriert zu werden. `{name}.{ext}` hängt an Ordner oder Dateien ohne Erweiterung keinen Punkt mehr an, und eine unveränderte Datei wird nicht mehr als Duplikat markiert, wenn eine andere Datei ihren Namen übernehmen will.

<!-- es -->
Correcciones al renombrar en lote: el interruptor «Añadir números» vuelve a funcionar con el patrón predeterminado `{name}`. Los nombres que ya llevan el número correcto se quedan como están en vez de renumerarse. `{name}.{ext}` ya no añade un punto final a carpetas ni a archivos sin extensión, y un archivo sin cambios ya no se marca como duplicado cuando otro intenta quedarse con su nombre.

<!-- fr -->
Corrections du renommage par lots : l'interrupteur « Ajouter des numéros » fonctionne de nouveau avec le motif par défaut `{name}`. Les noms qui portent déjà le bon numéro restent tels quels au lieu d'être renumérotés. `{name}.{ext}` n'ajoute plus de point final aux dossiers ni aux fichiers sans extension, et un fichier inchangé n'est plus marqué comme doublon quand un autre veut prendre son nom.

<!-- pt-BR -->
Correções ao renomear em lote: o interruptor "Adicionar números" volta a funcionar com o padrão `{name}`. Nomes que já têm o número certo ficam como estão, em vez de serem renumerados. `{name}.{ext}` não adiciona mais um ponto no final de pastas nem de arquivos sem extensão, e um arquivo sem alterações não é mais marcado como duplicado quando outro tenta ficar com o nome dele.

<!-- ru -->
Исправления пакетного переименования: переключатель «Добавлять номера» снова работает с шаблоном по умолчанию `{name}`. Имена, у которых уже правильный номер, остаются как есть, а не перенумеровываются. `{name}.{ext}` больше не добавляет точку в конце папкам и файлам без расширения, а неизменённый файл больше не помечается как дубликат, когда другой файл пытается занять его имя.
