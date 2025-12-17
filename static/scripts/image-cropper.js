// Image cropper for Instagram 4:5 aspect ratio
class ImageCropper {
    constructor(fileInputId, previewContainerId, aspectRatio = 4/5) {
        this.fileInput = document.getElementById(fileInputId);
        this.previewContainer = document.getElementById(previewContainerId);
        this.aspectRatio = aspectRatio;
        this.canvas = null;
        this.ctx = null;
        this.image = null;
        this.croppedImageData = null;
        this.isCropping = false;
        
        this.init();
    }
    
    init() {
        if (this.fileInput) {
            this.fileInput.addEventListener('change', (e) => this.handleFileSelect(e));
        }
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
        this.image = new Image();
        this.image.onload = () => {
            this.showCropper();
        };
        this.image.src = imageSrc;
    }
    
    showCropper() {
        // Create cropper UI
        const cropperHTML = `
            <div class="image-cropper-container">
                <div class="cropper-header mb-3">
                    <h6>Crop Image for Instagram (4:5 aspect ratio)</h6>
                    <p class="text-muted small">Drag to reposition, resize handles to adjust</p>
                </div>
                <div class="cropper-wrapper" style="position: relative; width: 100%; max-width: 500px; margin: 0 auto; background: #f0f0f0; border: 2px dashed #ccc; border-radius: 8px;">
                    <canvas id="cropper-canvas" style="display: block; max-width: 100%; cursor: move;"></canvas>
                </div>
                <div class="cropper-controls mt-3 text-center">
                    <button type="button" class="btn btn-primary btn-sm" onclick="imageCropper.applyCrop()">Apply Crop</button>
                    <button type="button" class="btn btn-secondary btn-sm" onclick="imageCropper.cancelCrop()">Cancel</button>
                </div>
                <input type="hidden" id="cropped-image-data" name="cropped_image_data">
            </div>
        `;
        
        this.previewContainer.innerHTML = cropperHTML;
        this.setupCanvas();
    }
    
    setupCanvas() {
        this.canvas = document.getElementById('cropper-canvas');
        this.ctx = this.canvas.getContext('2d');
        
        // Calculate canvas size (fit to container, maintain aspect ratio)
        const container = this.canvas.parentElement;
        const maxWidth = container.clientWidth - 20;
        const maxHeight = 600;
        
        // Calculate crop area size based on 4:5 aspect ratio
        let cropWidth, cropHeight;
        if (maxWidth / this.aspectRatio <= maxHeight) {
            cropWidth = maxWidth;
            cropHeight = maxWidth / this.aspectRatio;
        } else {
            cropHeight = maxHeight;
            cropWidth = maxHeight * this.aspectRatio;
        }
        
        this.canvas.width = cropWidth;
        this.canvas.height = cropHeight;
        
        // Calculate source crop area (center crop)
        const sourceAspect = this.image.width / this.image.height;
        const targetAspect = this.aspectRatio;
        
        let sx, sy, sw, sh;
        if (sourceAspect > targetAspect) {
            // Image is wider - crop width
            sh = this.image.height;
            sw = sh * targetAspect;
            sx = (this.image.width - sw) / 2;
            sy = 0;
        } else {
            // Image is taller - crop height
            sw = this.image.width;
            sh = sw / targetAspect;
            sx = 0;
            sy = (this.image.height - sh) / 2;
        }
        
        // Draw cropped image
        this.ctx.drawImage(
            this.image,
            sx, sy, sw, sh,  // source rectangle
            0, 0, cropWidth, cropHeight  // destination rectangle
        );
        
        this.croppedImageData = this.canvas.toDataURL('image/jpeg', 0.92);
        this.isCropping = true;
    }
    
    applyCrop() {
        if (!this.croppedImageData) return;
        
        // Create a blob from the cropped image
        const blob = this.dataURLtoBlob(this.croppedImageData);
        
        // Create a new File object and replace the file input
        const file = new File([blob], 'cropped-image.jpg', { type: 'image/jpeg' });
        const dataTransfer = new DataTransfer();
        dataTransfer.items.add(file);
        this.fileInput.files = dataTransfer.files;
        
        // Update preview
        this.updatePreview();
        
        // Hide cropper
        this.previewContainer.innerHTML = '';
        this.isCropping = false;
    }
    
    cancelCrop() {
        this.fileInput.value = '';
        this.previewContainer.innerHTML = '';
        this.isCropping = false;
    }
    
    updatePreview() {
        if (this.croppedImageData) {
            const previewHTML = `
                <div class="mt-2">
                    <img src="${this.croppedImageData}" alt="Cropped preview" class="img-thumbnail" style="max-height: 200px;">
                    <p class="text-success small mt-1 mb-0">
                        <i class="bi bi-check-circle"></i> Image cropped to 4:5 aspect ratio
                    </p>
                </div>
            `;
            this.previewContainer.innerHTML = previewHTML;
        }
    }
    
    dataURLtoBlob(dataURL) {
        const arr = dataURL.split(',');
        const mime = arr[0].match(/:(.*?);/)[1];
        const bstr = atob(arr[1]);
        let n = bstr.length;
        const u8arr = new Uint8Array(n);
        while (n--) {
            u8arr[n] = bstr.charCodeAt(n);
        }
        return new Blob([u8arr], { type: mime });
    }
}

// Initialize cropper when DOM is ready
let imageCropper;
document.addEventListener('DOMContentLoaded', function() {
    const mediaInput = document.getElementById('media');
    const previewContainer = document.getElementById('media-preview');
    
    if (mediaInput && previewContainer) {
        imageCropper = new ImageCropper('media', 'media-preview', 4/5);
    }
});

