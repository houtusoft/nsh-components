use crate::gallery::section;
use crate::ui::{self, FileUploadFiles, FileUploadFilter};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let files = signal(Vec::<String>::new());
    view().gap_4().child(
        section("FileUpload 文件上传").child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::file_upload()
                        .multiple(true)
                        .limit(5)
                        .accept(vec![FileUploadFilter::new("文档", ["md", "pdf", "txt"])])
                        .on_files(move |e: &FileUploadFiles| {
                            files.update(|list| {
                                list.extend(e.files.iter().map(|f| f.name.clone()));
                                list.extend(e.uris.iter().cloned());
                            });
                        })
                        .child(
                            ui::file_upload_dropzone()
                                .child(ui::file_upload_title().child("点击选择或拖入文件"))
                                .child(
                                    ui::file_upload_description()
                                        .child("支持 Markdown / PDF / TXT，最多 5 个"),
                                ),
                        ),
                )
                .child(text(move || format!("已选择 {} 个文件", files.get().len()))),
        ),
    )
}
