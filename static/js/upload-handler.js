// --- UPLOAD CONFIGURATION ---
const UPLOAD_SIZE_LIMIT_BYTES = 10 * 1024 * 1024 * 1024; // 10 GB
const UPLOAD_FILE_LIMIT = 1000;

const dropZone = document.getElementById('drop-zone');
const fileInput = document.getElementById('file-input');
const uploadForm = document.getElementById('upload-form');
const fileListContainer = document.getElementById('file-list');
const uploadButton = document.getElementById('upload-btn');
const fileLabel = document.getElementById('file-label');
let filesToUpload = [];
let draggedIndex = null;
let touchTimer = null;
let isTouchDragging = false;

// Initially hide the upload button
uploadButton.style.display = 'none';

const formatFileSize = (bytes) => {
    if (bytes === 0) return '0 Bytes';
    const k = 1024;
    const sizes = ['Bytes', 'KB', 'MB', 'GB', 'TB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + '\u00A0' + sizes[i];
};



const updateFileListAndSummary = () => {
    // 1. Render the list of files
    fileListContainer.innerHTML = '';
    filesToUpload.forEach((file, index) => {
        const fileItem = document.createElement('div');
        fileItem.className = 'file-item';
        fileItem.draggable = true;
        fileItem.addEventListener('dragstart', () => {
            draggedIndex = index;
            fileItem.classList.add('dragging');
        });
        fileItem.addEventListener('dragend', () => {
            fileItem.classList.remove('dragging');
        });

        // --- TOUCH EVENTS FOR MOBILE DRAG & DROP (with long press) ---
        const longPressDelay = 200; // A shorter delay feels more responsive

        fileItem.addEventListener('touchstart', (e) => {
            isTouchDragging = false;
            touchTimer = setTimeout(() => {
                isTouchDragging = true;
                draggedIndex = index;
                // Visually indicate the item is ready to be dragged
                fileItem.classList.add('dragging');
            }, longPressDelay);
        });

        fileItem.addEventListener('touchend', () => {
            clearTimeout(touchTimer);
            // The main finalization happens in the container's touchend
        });

        fileItem.addEventListener('touchmove', (e) => {
            // If the finger moves significantly before the timer, it's a scroll
            if (!isTouchDragging) {
                clearTimeout(touchTimer);
            }
        });

        fileItem.addEventListener('touchcancel', () => {
            clearTimeout(touchTimer);
            if (isTouchDragging) {
                const draggable = document.querySelector('.dragging');
                if (draggable) draggable.classList.remove('dragging');
                isTouchDragging = false;
            }
        });
        // --- END OF TOUCH EVENTS ---

        const fileDetails = document.createElement('div');
        fileDetails.className = 'file-details';

        const fileName = document.createElement('span');
        fileName.className = 'file-name';
        fileName.textContent = file.name;
        fileName.title = file.name;

        const fileSize = document.createElement('span');
        fileSize.className = 'file-size';
        fileSize.textContent = `(${formatFileSize(file.size)})`;

        fileDetails.appendChild(fileName);
        fileDetails.appendChild(fileSize);

        const removeBtn = document.createElement('button');
        removeBtn.className = 'remove-btn';
        removeBtn.textContent = '×';
        removeBtn.title = 'Remove file';
        removeBtn.onclick = () => {
            filesToUpload.splice(index, 1);
            updateFileListAndSummary();
        };

        fileItem.appendChild(fileDetails);
        fileItem.appendChild(removeBtn);
        fileItem.appendChild(removeBtn);
        fileListContainer.appendChild(fileItem);
    });

    // 2. Calculate total size and file count
    const totalSize = filesToUpload.reduce((acc, file) => acc + file.size, 0);
    const fileCount = filesToUpload.length;

    // 3. Update upload button state and text
    if (fileCount === 0) {
        uploadButton.style.display = 'none';
        uploadButton.disabled = true;
    } else {
        uploadButton.style.display = 'block';
        if (totalSize > UPLOAD_SIZE_LIMIT_BYTES) {
            uploadButton.disabled = true;
            uploadButton.value = `Error: Size exceeds ${formatFileSize(UPLOAD_SIZE_LIMIT_BYTES)} limit`;
        } else if (fileCount > UPLOAD_FILE_LIMIT) {
            uploadButton.disabled = true;
            uploadButton.value = `Error: Exceeds ${UPLOAD_FILE_LIMIT} file limit`;
        } else {
            uploadButton.disabled = false;
            const fileText = fileCount === 1 ? 'file' : 'files';
            uploadButton.value = `Upload ${fileCount} ${fileText} (${formatFileSize(totalSize)})`;
        }
    }
};

function getDragAfterElement(container, y) {
    const draggableElements = [...container.querySelectorAll('.file-item:not(.dragging)')];

    return draggableElements.reduce((closest, child) => {
        const box = child.getBoundingClientRect();
        const offset = y - box.top - box.height / 2;
        if (offset < 0 && offset > closest.offset) {
            return { offset: offset, element: child };
        } else {
            return closest;
        }
    }, { offset: Number.NEGATIVE_INFINITY }).element;
}

const handleFiles = (files) => {
    const newFiles = [...files].filter(file => {
        return !filesToUpload.some(existingFile => existingFile.name === file.name && existingFile.size === file.size);
    });

    if (filesToUpload.length + newFiles.length > UPLOAD_FILE_LIMIT) {
        alert(`You can only upload a maximum of ${UPLOAD_FILE_LIMIT} files.`);
        const remainingSlots = UPLOAD_FILE_LIMIT - filesToUpload.length;
        if (remainingSlots > 0) {
            filesToUpload.push(...newFiles.slice(0, remainingSlots));
        }
    } else {
        filesToUpload.push(...newFiles);
    }

    updateFileListAndSummary();
};

dropZone.addEventListener('click', () => {
    fileInput.click();
});

fileLabel.addEventListener('click', (e) => {
    e.preventDefault();
    e.stopPropagation();
    fileInput.click();
});

fileInput.addEventListener('change', () => {
    //handleFiles(fileInput.files);
    // Create a copy of files before resetting the input
    const files = Array.from(fileInput.files);
    fileInput.value = ''; // Reset input
    handleFiles(files);
});

dropZone.addEventListener('dragover', (e) => {
    e.preventDefault();
    dropZone.classList.add('dragover');
});

dropZone.addEventListener('dragleave', () => {
    dropZone.classList.remove('dragover');
});

dropZone.addEventListener('drop', (e) => {
    e.preventDefault();
    dropZone.classList.remove('dragover');
    handleFiles(e.dataTransfer.files);
});

fileListContainer.addEventListener('dragover', (e) => {
    e.preventDefault();
    const afterElement = getDragAfterElement(fileListContainer, e.clientY);
    const draggable = document.querySelector('.dragging');
    if (afterElement == null) {
        fileListContainer.appendChild(draggable);
    } else {
        fileListContainer.insertBefore(draggable, afterElement);
    }
});

// Handle touch movement for reordering on mobile
fileListContainer.addEventListener('touchmove', (e) => {
    if (isTouchDragging) {
        e.preventDefault(); // Prevent scrolling ONLY when a drag is active
        const touch = e.touches[0];
        const afterElement = getDragAfterElement(fileListContainer, touch.clientY);
        const draggable = document.querySelector('.dragging');
        if (draggable) {
            if (afterElement == null) {
                fileListContainer.appendChild(draggable);
            } else {
                fileListContainer.insertBefore(draggable, afterElement);
            }
        }
    }
});

fileListContainer.addEventListener('drop', (e) => {
    e.preventDefault(); // For desktop drop
    finalizeOrderUpdate();
});

fileListContainer.addEventListener('touchend', (e) => {
    if (isTouchDragging) {
        // e.preventDefault(); // To prevent firing a click event, if necessary
        finalizeOrderUpdate();
    }

    // Cleanup regardless of whether a drag happened
    clearTimeout(touchTimer);
    isTouchDragging = false;
    const draggable = document.querySelector('.dragging');
    if (draggable) {
        draggable.classList.remove('dragging');
    }
});

function finalizeOrderUpdate() {
    const draggable = document.querySelector('.dragging');
    if (!draggable || draggedIndex === null) return;

    const newIndex = [...fileListContainer.children].indexOf(draggable);

    // Ensure the element is still in the list and index is valid
    if (newIndex !== -1 && newIndex !== draggedIndex) {
        const [removed] = filesToUpload.splice(draggedIndex, 1);
        filesToUpload.splice(newIndex, 0, removed);
    }

    draggedIndex = null;
    // Re-render to update the list with correct indexes and listeners
    updateFileListAndSummary();
}

uploadForm.addEventListener('submit', (e) => {
    e.preventDefault();
    if (filesToUpload.length === 0) {
        alert('Please select one or more files to upload.');
        return;
    }

    const formData = new FormData();
    filesToUpload.forEach(file => {
        formData.append('files', file);
    });

    const xhr = new XMLHttpRequest();
    const progressBarContainer = document.getElementById('progress-container');
    const progressBar = document.getElementById('progress-bar');
    const uploadBtn = document.getElementById('upload-btn');

    // Hide the drop zone during upload
    dropZone.style.display = 'none';

    // Hide all remove buttons
    document.querySelectorAll('.remove-btn').forEach(button => {
        button.style.display = 'none';
    });

    progressBarContainer.style.display = 'block';
    uploadBtn.classList.add('uploading');
    uploadBtn.disabled = true;

    xhr.upload.addEventListener('progress', (event) => {
        if (event.lengthComputable) {
            const percentComplete = (event.loaded / event.total) * 100;
            progressBar.style.width = percentComplete + '%';
            uploadBtn.value = `Uploading... ${Math.round(percentComplete)}%`;
        }
    });

    xhr.addEventListener('load', () => {
        if (xhr.status >= 200 && xhr.status < 300) {
            try {
                // Assuming the server responds with a JSON object containing a redirect_url
                const response = JSON.parse(xhr.responseText);
                const redirectUrl = response.redirect_url;

                if (redirectUrl) {
                    window.location.href = redirectUrl;
                } else {
                    console.error('Server response did not contain a redirect_url.');
                    alert('Upload successful, but no redirect URL was provided.');
                    resetUploadUI();
                }
            } catch (e) {
                console.error('Failed to parse server response as JSON:', e);
                alert('Upload successful, but an error occurred processing the server response.');
                resetUploadUI();
            }
        } else {
            alert('Upload failed.');
            resetUploadUI();
        }
    });

    xhr.addEventListener('error', () => {
        alert('An error occurred during upload.');
        resetUploadUI();
    });

    xhr.addEventListener('abort', () => {
        alert('Upload aborted.');
        resetUploadUI();
    });

    xhr.open('POST', '/api/upload', true);
    xhr.send(formData);

    function resetUploadUI() {
        // Show the drop zone again
        dropZone.style.display = 'block';
        // Show all remove buttons again
        document.querySelectorAll('.remove-btn').forEach(button => {
            button.style.display = 'block'; // Or 'initial', or ''
        });
        progressBarContainer.style.display = 'none';
        progressBar.style.width = '0%';
        uploadBtn.classList.remove('uploading');
        uploadBtn.disabled = false;
        filesToUpload = [];
        updateFileListAndSummary(); // to reset button text
    }
});

// Initial render
updateFileListAndSummary();
