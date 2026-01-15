import static com.kms.katalon.core.checkpoint.CheckpointFactory.findCheckpoint
import static com.kms.katalon.core.testcase.TestCaseFactory.findTestCase
import static com.kms.katalon.core.testdata.TestDataFactory.findTestData
import static com.kms.katalon.core.testobject.ObjectRepository.findTestObject
import static com.kms.katalon.core.testobject.ObjectRepository.findWindowsObject
import com.kms.katalon.core.checkpoint.Checkpoint as Checkpoint
import com.kms.katalon.core.cucumber.keyword.CucumberBuiltinKeywords as CucumberKW
import com.kms.katalon.core.mobile.keyword.MobileBuiltInKeywords as Mobile
import com.kms.katalon.core.model.FailureHandling as FailureHandling
import com.kms.katalon.core.testcase.TestCase as TestCase
import com.kms.katalon.core.testdata.TestData as TestData
import com.kms.katalon.core.testng.keyword.TestNGBuiltinKeywords as TestNGKW
import com.kms.katalon.core.testobject.TestObject as TestObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webui.keyword.WebUiBuiltInKeywords as WebUI
import com.kms.katalon.core.windows.keyword.WindowsBuiltinKeywords as Windows
import internal.GlobalVariable as GlobalVariable
import org.openqa.selenium.Keys as Keys
import com.kms.katalon.core.testobject.RequestObject as RequestObject
import com.kms.katalon.core.util.KeywordUtil as KeywordUtil
import mii.JsonParser as JsonParser
import org.apache.commons.lang.RandomStringUtils as RandStr

def variable = [:]

variable.put('Content_Type', Content_Type)

variable.put('chargeBearer', chargeBearer)

variable.put('transactionPurpose', transactionPurpose)

variable.put('endToEndID', endToEndID)

variable.put('transactionID', transactionID)

variable.put('settlementCurrency', settlementCurrency)

variable.put('requestID', requestID)

variable.put('requestDate', requestDate)

variable.put('settlementAmount', settlementAmount)

variable.put('numberOfTrx', numberOfTrx)

variable.put('settlementMethod', settlementMethod)

variable.put('channelType', channelType)

variable.put('settlementDate', settlementDate)

variable.put('originatingBIC', originatingBIC)

variable.put('paymentInfo', paymentInfo)

variable.put('oriEndToEndID', oriEndToEndID)

variable.put('receivingBIC', receivingBIC)

variable.put('accountID', accountID)

variable.put('accountID2', accountID2)

RequestObject request = findTestObject('Incoming/37. Acount Inquiry - Transaction management status Inactive (seting dari portal)', variable)

def response = WS.sendRequest(request)

def bodyResponse = response.getResponseBodyContent()

WS.comment(bodyResponse)

JsonParser.prettier(bodyResponse)

CustomKeywords.'mii.AccountInquiryinc.compareResponseCode'(bodyResponse, 'U')

