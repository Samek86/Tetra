---
default: patch
---

Search index reliability: when too many changes arrive at once or a folder can't be listed completely, Tetra now remembers that a rebuild is needed across restarts instead of letting the checkpoint skip past the missing changes, and a partial folder listing no longer marks the files it didn't see as deleted.

<!-- ja -->
検索インデックスの信頼性を向上しました。一度に大量の変更が届いた場合やフォルダーを完全に一覧できなかった場合に、チェックポイントが不足した変更を飛び越えないよう、再構築が必要であることを再起動をまたいで記憶します。また、フォルダーの一覧が一部だけだった場合に、確認できなかったファイルを削除済みとして扱うことがなくなりました。

<!-- ko -->
검색 인덱스 안정성: 한 번에 너무 많은 변경이 발생하거나 폴더를 완전히 나열하지 못하면 체크포인트가 누락된 변경을 건너뛰지 않도록 재시작 후에도 재빌드 필요성을 기억합니다. 또한 폴더 목록이 일부만 확보된 경우 보지 못한 파일을 삭제된 것으로 표시하지 않습니다.

<!-- zh-TW -->
搜尋索引可靠性：當一次湧入太多變更或資料夾無法完整列出時，Tetra 現在會跨重新啟動記住需要重建，不再讓檢查點跳過遺漏的變更；部分資料夾清單也不再把沒看到的檔案標記為已刪除。

<!-- zh-CN -->
搜索索引可靠性：当一次涌入太多更改或文件夹无法完整列出时，Tetra 现在会跨重启记住需要重建，不再让检查点跳过遗漏的更改；部分文件夹列表也不再把没看到的文件标记为已删除。

<!-- de -->
Zuverlässigkeit des Suchindex: Treffen zu viele Änderungen gleichzeitig ein oder kann ein Ordner nicht vollständig aufgelistet werden, merkt sich Tetra jetzt über Neustarts hinweg, dass eine Neuerstellung erforderlich ist, statt zuzulassen, dass der Prüfpunkt über fehlende Änderungen hinwegspringt; eine unvollständige Ordnerauflistung markiert die nicht erfassten Dateien nicht mehr als gelöscht.

<!-- es -->
Fiabilidad del índice de búsqueda: cuando llegan demasiados cambios a la vez o no se puede enumerar una carpeta por completo, Tetra ahora recuerda entre reinicios que es necesario reconstruirlo, en lugar de permitir que el punto de control se salte los cambios que faltan; además, un listado parcial de una carpeta ya no marca como eliminados los archivos que no llegó a ver.

<!-- fr -->
Fiabilité de l’index de recherche : lorsque trop de modifications arrivent en même temps ou qu’un dossier ne peut pas être entièrement énuméré, Tetra mémorise désormais qu’une reconstruction est nécessaire, même après un redémarrage, au lieu de laisser le point de contrôle ignorer les modifications manquantes, et une liste partielle de dossier ne marque plus comme supprimés les fichiers qu’elle n’a pas vus.

<!-- pt-BR -->
Confiabilidade do índice de pesquisa: quando muitas alterações chegam de uma só vez ou uma pasta não pode ser listada por completo, o Tetra agora mantém registrada a necessidade de reconstrução após reinicializações, em vez de deixar o ponto de verificação avançar além das alterações ausentes, e uma listagem parcial de pasta não marca mais como excluídos os arquivos que não foram vistos.

<!-- ru -->
Надежность индекса поиска: если одновременно поступает слишком много изменений или папку не удается перечислить полностью, Tetra теперь сохраняет сведения о необходимости перестроения после перезапуска, не позволяя контрольной точке пропустить отсутствующие изменения; частичный список содержимого папки больше не помечает файлы, которые не были в нем обнаружены, как удаленные.
