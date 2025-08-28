package com.example.rimg_example

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.Uri
import android.os.Bundle
import android.util.Log
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Image
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material3.Button
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.unit.dp
import com.example.rimg_example.ui.theme.RImgTheme
import io.github.thatworld.rimg.RImg

class MainActivity : ComponentActivity() {
    companion object {
        private const val TAG = "Rimg"

        init {
            System.loadLibrary("native_lib")
        }
    }

    private val originalBitmap: MutableState<Bitmap?> = mutableStateOf(null)
    private val originalSize: MutableState<Float?> = mutableStateOf(null)

    private val compressBitmap: MutableState<Bitmap?> = mutableStateOf(null)
    private val compressSize: MutableState<Float?> = mutableStateOf(null)

    private val selectPictureLauncher = registerForActivityResult(ActivityResultContracts.GetContent()) { uri ->
        uri ?: return@registerForActivityResult
        onSelectedPicture(uri)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            RImgTheme {
                Scaffold(
                    modifier = Modifier.fillMaxSize(),
                ) { innerPadding ->
                    ContentView(Modifier.padding(innerPadding))
                }
            }
        }
    }

    override fun onDestroy() {
        super.onDestroy()
        originalBitmap.value?.recycle()
        compressBitmap.value?.recycle()
    }

    @Composable
    private fun ContentView(
        modifier: Modifier,
    ) {
        LazyColumn(
            verticalArrangement = Arrangement.Center,
            horizontalAlignment = Alignment.CenterHorizontally,
            modifier = modifier.fillMaxSize(),
        ) {
            item {
                Button(
                    onClick = {
                        selectPictureLauncher.launch("image/*")
                    }
                ) {
                    Text(text = "Select Image")
                }
            }

            item {
                Row(Modifier.padding(horizontal = 8.dp)) {
                    if (originalBitmap.value != null) {
                        originalBitmap.value?.let { bitmap ->
                            Column(
                                horizontalAlignment = Alignment.CenterHorizontally,
                                modifier = modifier
                                    .weight(1f)
                                    .border(1.dp, color = Color.Black)
                            ) {
                                Text(
                                    text = "Original Size: %.2f MB.".format(originalSize.value),
                                    modifier = Modifier.padding(4.dp)
                                )
                                Image(
                                    bitmap = bitmap.asImageBitmap(),
                                    contentDescription = null,
                                )
                            }
                        }
                    }

                    if (compressBitmap.value != null) {
                        compressBitmap.value?.let { bitmap ->
                            Spacer(modifier.padding(horizontal = 4.dp))
                            Column(
                                horizontalAlignment = Alignment.CenterHorizontally,
                                modifier = modifier
                                    .weight(1f)
                                    .border(1.dp, color = Color.Black)
                            ) {
                                Text(
                                    text = "Compressed Size: %.2f MB.".format(compressSize.value),
                                    modifier = Modifier.padding(4.dp)
                                )
                                Image(
                                    bitmap = bitmap.asImageBitmap(),
                                    contentDescription = null,
                                )
                            }
                        }
                    }
                }
            }
        }
    }

    private fun onSelectedPicture(uri: Uri) {
        contentResolver.openInputStream(uri)?.use { inputStream ->
            val originalBytes = inputStream.readBytes()
            val originalMb = originalBytes.size / 1024f / 1024f
            Log.i(TAG, "Original picture size = $originalMb MB")
            originalSize.value = originalMb
            val originalBitmap = BitmapFactory.decodeByteArray(originalBytes, 0, originalBytes.size)
                .also { this.originalBitmap.value = it }
            RImg.testBitmap(originalBitmap)

            val compressedBytes = RImg.lubanCompress(originalBytes)
            val compressedMb = compressedBytes.size / 1024f / 1024f
            Log.i(TAG, "Compressed picture size = $compressedMb MB")
            compressSize.value = compressedMb
            val compressedBitmap = BitmapFactory.decodeByteArray(compressedBytes, 0, compressedBytes.size)
                .also { this.compressBitmap.value = it }
            RImg.testBitmap(compressedBitmap)
        }
    }
}