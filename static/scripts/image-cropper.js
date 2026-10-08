// Image cropper for Instagram 4:5 aspect ratio using Cropper.js
// https://github.com/fengyuanchen/cropperjs
class ImageCropper {
    constructor(fileInputId, previewContainerId, aspectRatio = 4/5) {
        this.fileInput = document.getElementById(fileInputId);
        this.previewContainer = document.getElementById(previewContainerId);
        this.aspectRatio = aspectRatio;
        this.selectedRatio = 4/5; // Current selection (4:5 or 5:4)
        this.selectedRatioLabel = '4:5';
        this.cropper = null;
        this.cropperImage = null;
        this.croppedImageData = null;
        this.isCropping = false;

        this.init();
    }

    init() {
        if (this.fileInput) {
            this.fileInput.addEventListener('change', (e) => this.handleFileSelect(e));
        }
        this.setupControlHandlers();
    }

    handleFileSelect(event) {
        const file = event.target.files[0];
        if (!file) return;

        // Only process image files
        if (!file.type.startsWith('image/')) {
            alert('Please select an image file');
            return;
        }

        const reader = new FileReader();
        reader.onload = (e) => {
            this.loadImage(e.target.result);
        };
        reader.readAsDataURL(file);
    }

    loadImage(imageSrc) {
        this.showCropper(imageSrc);
    }

    showCropper(imageSrc) {
        const cropperHTML = `
            <div class="image-cropper-container">
                <div class="cropper-header mb-3">
                    <h6>Crop Image for Instagram</h6>
                    <p class="text-muted small">Drag to reposition • Use handles to resize • Scroll or pinch to zoom • Double-click to switch move/crop mode</p>
                    <div class="btn-group btn-group-sm mt-2" role="group">
                        <input type="radio" class="btn-check" name="cropper-aspect-ratio" id="aspect-4-5" value="4:5" checked>
                        <label class="btn btn-outline-primary" for="aspect-4-5" data-cropper-action="aspect-4-5">4:5 (Portrait)</label>
                        <input type="radio" class="btn-check" name="cropper-aspect-ratio" id="aspect-5-4" value="5:4">
                        <label class="btn btn-outline-primary" for="aspect-5-4" data-cropper-action="aspect-5-4">5:4 (Landscape)</label>
                    </div>
                </div>
                <div class="cropper-wrapper" style="width: 100%; height: 400px; background: #f0f0f0; border: 2px dashed #ccc; border-radius: 8px;">
                    <img id="cropper-image" src="" alt="Crop preview" style="display: block; max-width: 100%;">
                </div>
                <div class="cropper-controls mt-3 d-flex flex-wrap gap-2 justify-content-center align-items-center">
                    <button type="button" class="btn btn-outline-secondary btn-sm" data-cropper-action="rotate-left" title="Rotate left">
                        <i class="bi bi-arrow-counterclockwise"></i> Rotate Left
                    </button>
                    <button type="button" class="btn btn-outline-secondary btn-sm" data-cropper-action="rotate-right" title="Rotate right">
                        <i class="bi bi-arrow-clockwise"></i> Rotate Right
                    </button>
                    <button type="button" class="btn btn-outline-secondary btn-sm" data-cropper-action="zoom-in" title="Zoom in">
                        <i class="bi bi-zoom-in"></i> Zoom In
                    </button>
                    <button type="button" class="btn btn-outline-secondary btn-sm" data-cropper-action="zoom-out" title="Zoom out">
                        <i class="bi bi-zoom-out"></i> Zoom Out
                    </button>
                    <button type="button" class="btn btn-outline-secondary btn-sm" data-cropper-action="reset" title="Reset">
                        <i class="bi bi-arrow-counterclockwise"></i> Reset
                    </button>
                    <div class="flex-grow-1"></div>
                    <button type="button" class="btn btn-primary btn-sm" data-cropper-action="apply" title="Apply crop">Apply Crop</button>
                    <button type="button" class="btn btn-secondary btn-sm" data-cropper-action="cancel" title="Cancel">Cancel</button>
                </div>
            </div>
        `;

        this.previewContainer.innerHTML = cropperHTML;
        this.cropperImage = document.getElementById('cropper-image');
        this.selectedRatio = 4/5;
        this.selectedRatioLabel = '4:5';
        this.cropperImage.src = imageSrc;

        this.cropperImage.onload = () => {
            if (this.cropper) {
                this.cropper.destroy();
                this.cropper = null;
            }
            // Defer init until after layout so container dimensions are correct
            requestAnimationFrame(() => {
                if (!this.cropperImage.parentElement) return; // User may have cancelled
                this.cropper = new Cropper(this.cropperImage, {
                aspectRatio: this.selectedRatio,
                viewMode: 1,
                dragMode: 'move',
                autoCropArea: 0.8,
                restore: false,
                guides: true,
                center: true,
                highlight: true,
                cropBoxMovable: true,
                cropBoxResizable: true,
                toggleDragModeOnDblclick: false,
                zoomable: true,
                zoomOnTouch: true,
                zoomOnWheel: true,
                wheelZoomRatio: 0.1,
                movable: true,
                rotatable: true,
                scalable: true,
            });
                this.isCropping = true;
            });
        };
    }

    setupControlHandlers() {
        this.previewContainer.addEventListener('click', (e) => {
            const action = e.target.closest('[data-cropper-action]')?.getAttribute('data-cropper-action');
            if (!action) return;
            // Don't preventDefault for aspect-ratio so radio buttons toggle visually
            if (action !== 'aspect-4-5' && action !== 'aspect-5-4') {
                e.preventDefault();
            }
            switch (action) {
                case 'aspect-4-5': this.setAspectRatio(4/5); break;
                case 'aspect-5-4': this.setAspectRatio(5/4); break;
                case 'rotate-left': this.rotate(-90); break;
                case 'rotate-right': this.rotate(90); break;
                case 'zoom-in': this.zoom(0.1); break;
                case 'zoom-out': this.zoom(-0.1); break;
                case 'reset': this.reset(); break;
                case 'apply': this.applyCrop(); break;
                case 'cancel': this.cancelCrop(); break;
                case 'remove': this.removeCropped(); break;
            }
        });
    }

    setAspectRatio(ratio) {
        this.selectedRatio = ratio;
        this.selectedRatioLabel = ratio === 5/4 ? '5:4' : '4:5';
        if (this.cropper) {
            this.cropper.setAspectRatio(ratio);
        }
    }

    rotate(degree) {
        if (this.cropper) {
            this.cropper.rotate(degree);
        }
    }

    zoom(ratio) {
        if (this.cropper) {
            this.cropper.zoom(ratio);
        }
    }

    reset() {
        if (this.cropper) {
            this.cropper.reset();
        }
    }

    applyCrop() {
        if (!this.cropper) return;

        const canvas = this.cropper.getCroppedCanvas({
            maxWidth: 4096,
            maxHeight: 4096,
            imageSmoothingEnabled: true,
            imageSmoothingQuality: 'high',
            fillColor: '#fff',
        });

        if (!canvas) return;

        canvas.toBlob((blob) => {
            if (!blob) return;

            this.croppedImageData = canvas.toDataURL('image/jpeg', 0.92);

            const file = new File([blob], 'cropped-image.jpg', { type: 'image/jpeg' });
            const dataTransfer = new DataTransfer();
            dataTransfer.items.add(file);
            this.fileInput.files = dataTransfer.files;

            this.cropper.destroy();
            this.cropper = null;

            this.updatePreview();
            this.isCropping = false;
        }, 'image/jpeg', 0.92);
    }

    cancelCrop() {
        if (this.cropper) {
            this.cropper.destroy();
            this.cropper = null;
        }
        this.fileInput.value = '';
        this.previewContainer.innerHTML = '';
        this.croppedImageData = null;
        this.isCropping = false;
    }

    updatePreview() {
        if (this.croppedImageData) {
            const previewHTML = `
                <div class="mt-2 position-relative d-inline-block">
                    <img src="${this.croppedImageData}" alt="Cropped preview" class="img-thumbnail" style="max-height: 200px;">
                    <button type="button" class="btn btn-sm btn-danger position-absolute top-0 end-0 m-1" data-cropper-action="remove" title="Remove and choose another">
                        <i class="bi bi-x"></i>
                    </button>
                    <p class="text-success small mt-1 mb-0">
                        <i class="bi bi-check-circle"></i> Image cropped to ${this.selectedRatioLabel} aspect ratio
                    </p>
                </div>
            `;
            this.previewContainer.innerHTML = previewHTML;
        }
    }

    removeCropped() {
        this.fileInput.value = '';
        this.croppedImageData = null;
        this.previewContainer.innerHTML = '';
    }
}

// Initialize cropper when DOM is ready
// Assign to window so inline onclick handlers can find it
document.addEventListener('DOMContentLoaded', function() {
    const mediaInput = document.getElementById('media');
    const previewContainer = document.getElementById('media-preview');

    if (mediaInput && previewContainer) {
        window.imageCropper = new ImageCropper('media', 'media-preview', 4/5);
    }
});
